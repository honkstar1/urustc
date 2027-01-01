//! What `throw` tells Microsoft's runtime about the type of the object:
//! `_TI` (its qualifiers and destructor), `_CTA` (the types that catch it) and
//! one `_CT` for each of those, with names and layout as clang writes them.

use super::entity_records_h::ClassEntity;
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::lowir_instruction_h::SymbolId;
use super::lowir_program_h::DataItem;
use super::lowir_types_h::TypeKind as IrKind;
use super::microsoft_writer_h::MsWriter;
use super::program_lowering_h::{EntryVariant, Locality, LoweringError, UnitLowering};
use super::semantic_types_h::{Access, Type, TypeKind, kConst, kVolatile};
use super::symbol_lowering_cpp::SymbolFailure;
use super::vtable_lowering_cpp::ScalarItem;
use super::vtable_records_h::VirtualBaseCount;
use crate::compat::{byte_string::ByteString, node::Must as _};
use std::ffi::CStr;
use std::ptr;

/// The object is not of a class, so its bytes are the value.
const SCALAR: u64 = 1;

/// One type that catches the object, and where that part of it is. No type
/// stands for `void*`.
struct Catchable<'u> {
    r#type: Option<&'u Type>,
    offset: u64,
}

fn refused(location: u32, message: &'static CStr) -> SymbolFailure {
    match LoweringError::new(location, message) {
        Ok(error) => error.into(),
        Err(error) => error.into(),
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// `cls` and its bases, in preorder, with whether each is reached by
    /// public bases only.
    fn ms_catch_hierarchy(
        &self,
        cls: &'u ClassEntity,
        offset: u64,
        public: bool,
        out: &mut Vec<(&'u ClassEntity, u64, bool)>,
        location: u32,
    ) -> Result<(), SymbolFailure> {
        if VirtualBaseCount(cls) != 0 || out.len() == 4096 {
            return Err(refused(
                location,
                c"unsupported for x86_64-pc-windows-msvc: throw of a class with virtual bases",
            ));
        }
        out.push((cls, offset, public));
        let mut next = cls.bases.get();
        while let Some(edge) = next {
            next = edge.next.get();
            self.ms_catch_hierarchy(
                edge.class(),
                offset + edge.offset.get(),
                public && edge.access.get() == Access::Public,
                out,
                location,
            )?;
        }
        Ok(())
    }

    /// The public unambiguous bases of `cls`, itself first.
    fn ms_catch_bases(
        &self,
        cls: &'u ClassEntity,
        location: u32,
    ) -> Result<Vec<(&'u ClassEntity, u64)>, SymbolFailure> {
        let mut all = Vec::new();
        self.ms_catch_hierarchy(cls, 0, true, &mut all, location)?;
        Ok(all
            .iter()
            .filter(|&&(cls, _, public)| {
                public && all.iter().filter(|other| ptr::eq(other.0, cls)).count() == 1
            })
            .map(|&(cls, offset, _)| (cls, offset))
            .collect())
    }

    fn ms_catchable_types(
        &self,
        ty: &'u Type,
        location: u32,
    ) -> Result<Vec<Catchable<'u>>, SymbolFailure> {
        let mut out = Vec::new();
        if ty.kind == TypeKind::Class {
            let cls = ty.class_entity().must();
            self.size_of(ty, location)?;
            for (base, offset) in self.ms_catch_bases(cls, location)? {
                let r#type = base.base.r#type.get().must().unqualified_type();
                out.push(Catchable {
                    r#type: Some(r#type),
                    offset,
                });
            }
            return Ok(out);
        }
        let pointee = match ty.kind {
            TypeKind::Pointer => ty.element_type(),
            _ => None,
        };
        let Some(pointee) = pointee else {
            out.push(Catchable {
                r#type: Some(ty),
                offset: 0,
            });
            // A handler of `void*` takes a thrown `nullptr`.
            if ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT {
                out.push(Catchable {
                    r#type: None,
                    offset: 0,
                });
            }
            return Ok(out);
        };
        let pointee = pointee.unqualified_type();
        match pointee.class_entity() {
            Some(cls) if pointee.kind == TypeKind::Class && cls.complete.get() => {
                self.size_of(pointee, location)?;
                for (base, offset) in self.ms_catch_bases(cls, location)? {
                    let base = base.base.r#type.get().must().unqualified_type();
                    let r#type = self.unit_graph().types.pointer(base)?;
                    out.push(Catchable {
                        r#type: Some(r#type),
                        offset,
                    });
                }
            }
            _ => out.push(Catchable {
                r#type: Some(ty),
                offset: 0,
            }),
        }
        let void =
            pointee.kind == TypeKind::Fundamental && pointee.fundamental == FundamentalType::Void;
        if !void && pointee.kind != TypeKind::Function {
            out.push(Catchable {
                r#type: None,
                offset: 0,
            });
        }
        Ok(out)
    }

    /// The copy constructor that the runtime calls for a handler by value:
    /// none for a class whose bytes are copied.
    fn ms_thrown_copy(
        &self,
        ty: &'u Type,
        location: u32,
    ) -> Result<Option<(&'u FunctionEntity, SymbolId)>, SymbolFailure> {
        if ty.kind != TypeKind::Class {
            return Ok(None);
        }
        let cls = ty.class_entity().must();
        let Some(constructor) = self.analyzer().thrown_copy_constructor(cls)? else {
            return Ok(None);
        };
        if constructor.trivial.get() {
            return Ok(None);
        }
        if constructor.signature.get().must().param_list().len() != 1 {
            return Err(refused(
                location,
                c"unsupported for x86_64-pc-windows-msvc: throw of a class whose copy \
                  constructor has default arguments",
            ));
        }
        self.demand(constructor, EntryVariant::Complete)?;
        let symbol = self.entry_symbol(constructor, EntryVariant::Complete)?;
        Ok(Some((constructor, symbol)))
    }

    fn ms_catchable_type(
        &self,
        entry: &Catchable<'u>,
        location: u32,
    ) -> Result<SymbolId, SymbolFailure> {
        let (code, size, copy, internal) = match entry.r#type {
            Some(ty) => (
                self.ms_type_code(ty)?,
                self.size_of(ty, location)?,
                self.ms_thrown_copy(ty, location)?,
                self.type_locality(ty, false)? != Locality::External,
            ),
            None => (ByteString::from_bytes(b"PEAX")?, 8, None, false),
        };
        let mut name = ByteString::from_bytes(b"_CT??_R0")?;
        name.append(code.as_bytes())?;
        name.append(b"@8")?;
        if let Some((constructor, _)) = copy {
            let mut spelled = MsWriter::default();
            self.ms_function_symbol(&mut spelled, constructor)?;
            name.append(&spelled.finish())?;
        }
        name.append(format!("{size}").as_bytes())?;
        if entry.offset != 0 {
            name.append(format!("{}", entry.offset).as_bytes())?;
        }
        let (symbol, fresh) = self.ms_rtti_symbol(&name, internal)?;
        if !fresh {
            return Ok(symbol);
        }
        let descriptor = self.ms_descriptor_of(&code, internal)?;
        let class = entry.r#type.is_some_and(|ty| ty.kind == TypeKind::Class);
        let properties = if class { 0 } else { SCALAR };
        let items = [
            ScalarItem(IrKind::I32, properties),
            self.image_relative(descriptor),
            ScalarItem(IrKind::I32, entry.offset),
            // No virtual base to find the part through.
            ScalarItem(IrKind::I32, u64::from(u32::MAX)),
            ScalarItem(IrKind::I32, 0),
            ScalarItem(IrKind::I32, size),
            self.ms_optional_rva(copy.map(|(_, symbol)| symbol)),
        ];
        self.ms_rtti_data(symbol, &items, internal)?;
        Ok(symbol)
    }

    fn ms_optional_rva(&self, symbol: Option<SymbolId>) -> DataItem {
        match symbol {
            Some(symbol) => self.image_relative(symbol),
            None => ScalarItem(IrKind::I32, 0),
        }
    }

    /// The `_TI` of an object of type `ty`.
    pub(super) fn ms_throw_information(
        &self,
        ty: &'u Type,
        location: u32,
    ) -> Result<SymbolId, SymbolFailure> {
        let mut ty = ty.canonical_type().unqualified_type();
        let mut qualifiers = 0;
        let mut letters = Vec::new();
        if ty.kind == TypeKind::Pointer {
            let pointee = ty.element_type().must();
            if pointee.cv & kConst != 0 {
                qualifiers |= 1;
                letters.push(b'C');
            }
            if pointee.cv & kVolatile != 0 {
                qualifiers |= 2;
                letters.push(b'V');
            }
            ty = self
                .unit_graph()
                .types
                .pointer(pointee.unqualified_type())?;
        }
        let code = self.ms_type_code(ty)?;
        let types = self.ms_catchable_types(ty, location)?;
        let internal = self.type_locality(ty, false)? != Locality::External;
        let count = format!("{}", types.len());
        let mut name = ByteString::from_bytes(b"_TI")?;
        name.append(&letters)?;
        name.append(count.as_bytes())?;
        name.append(code.as_bytes())?;
        let (symbol, fresh) = self.ms_rtti_symbol(&name, internal)?;
        if !fresh {
            return Ok(symbol);
        }
        let mut entries = vec![ScalarItem(IrKind::I32, types.len() as u64)];
        for entry in &types {
            let catchable = self.ms_catchable_type(entry, location)?;
            entries.push(self.image_relative(catchable));
        }
        let mut name = ByteString::from_bytes(b"_CTA")?;
        name.append(count.as_bytes())?;
        name.append(code.as_bytes())?;
        let (array, array_fresh) = self.ms_rtti_symbol(&name, internal)?;
        if array_fresh {
            self.ms_rtti_data(array, &entries, internal)?;
        }
        let mut destructor = None;
        if ty.kind == TypeKind::Class
            && let Some(function) = ty.class_entity().must().destructor.get()
            && !function.trivial.get()
        {
            self.demand(function, EntryVariant::Complete)?;
            destructor = Some(self.entry_symbol(function, EntryVariant::Complete)?);
        }
        let items = [
            ScalarItem(IrKind::I32, qualifiers),
            self.ms_optional_rva(destructor),
            ScalarItem(IrKind::I32, 0),
            self.image_relative(array),
        ];
        self.ms_rtti_data(symbol, &items, internal)?;
        Ok(symbol)
    }
}
