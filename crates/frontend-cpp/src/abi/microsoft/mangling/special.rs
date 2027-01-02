//! Names of entities the Microsoft ABI adds to what the source declares.

use super::types::Qualifiers;
use crate::compat::byte_string::ByteString;
use crate::entity_records_h::{ClassEntity, VariableEntity};
use crate::function_records_h::FunctionEntity;
use crate::microsoft_writer_h::MsWriter;
use crate::program_lowering_h::{EntryVariant, UnitLowering};
use crate::semantic_graph_h::ScopeKind;
use crate::semantic_types_h::{Type as SemanticType, TypeKind as SemanticTypeKind};
use crate::symbol_lowering_cpp::SymbolFailure;
use crate::virtual_bases_cpp::Vtordisp;

/// What a thunk does to `this`.
#[derive(Clone, Copy)]
pub struct Adjustor {
    /// Added to it.
    pub offset: i64,
    /// Done first.
    pub vtordisp: Option<Vtordisp>,
}

#[derive(Clone, Copy)]
pub enum MsSpecialName<'n, 'u> {
    /// `??_7`: the vftable of `class` for the base subobject that `path`
    /// names (empty when the class has one vftable).
    VfTable {
        class: &'u ClassEntity,
        path: &'n [&'u ClassEntity],
    },
    /// `??_8`: a vbtable, with the path as for a vftable.
    VbTable {
        class: &'u ClassEntity,
        path: &'n [&'u ClassEntity],
    },
    /// `??_F`: calls a default constructor that has parameters.
    DefaultClosure(&'u FunctionEntity),
    /// `??_D`: destroys an object of the class with its virtual bases.
    VbaseDestructor(&'u FunctionEntity),
    /// `??_G`: destroys and, by its flag, deallocates.
    ScalarDeletingDestructor(&'u FunctionEntity),
    /// `??_E`: the same for arrays, the vftable's entry.
    VectorDeletingDestructor(&'u FunctionEntity),
    /// A thunk that adjusts `this` and enters the virtual function, or a
    /// class's vector deleting destructor.
    Adjustor {
        function: &'u FunctionEntity,
        adjustor: Adjustor,
    },
    /// `??_R1`: a base class of a hierarchy, at `offset` with `flags`; a
    /// virtual base is found through the vbtable entry at `slot` of the vbptr
    /// at `vbptr`.
    BaseClass {
        class: &'u ClassEntity,
        offset: u64,
        vbptr: i32,
        slot: u32,
        flags: u32,
    },
    /// `??_R2`: the base classes of `class`.
    BaseClassArray(&'u ClassEntity),
    /// `??_R3`: the hierarchy of `class`.
    ClassHierarchy(&'u ClassEntity),
    /// `??_R4`: the complete object locator before a vftable, named like it.
    Locator {
        class: &'u ClassEntity,
        path: &'n [&'u ClassEntity],
    },
    /// `??_9`: calls the virtual function at byte `offset` of the vftable,
    /// for a pointer to member function.
    VirtualCallThunk { class: &'u ClassEntity, offset: u64 },
    /// `??__E`: a variable's dynamic initializer.
    DynamicInitializer(&'u VariableEntity),
    /// `??__F`: the destructor that exit runs for a variable.
    AtExitDestructor(&'u VariableEntity),
    /// `?$TSS<n>@`: the guard of a function's thread-safe static.
    ThreadSafeGuard(&'u VariableEntity),
    /// `??__J`: the word with the guard bits of a function's thread-local
    /// statics.
    ThreadLocalGuard(&'u VariableEntity),
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn ms_special_name(
        &self,
        special: MsSpecialName<'_, 'u>,
    ) -> Result<ByteString, SymbolFailure> {
        use MsSpecialName as S;
        let mut w = MsWriter::default();
        match special {
            S::VfTable { class, path } => self.ms_table(&mut w, b"??_7", b"6B", class, path)?,
            S::VbTable { class, path } => self.ms_table(&mut w, b"??_8", b"7B", class, path)?,
            S::Locator { class, path } => self.ms_table(&mut w, b"??_R4", b"6B", class, path)?,
            S::BaseClass {
                class,
                offset,
                vbptr,
                slot,
                flags,
            } => {
                w.put(b"??_R1");
                w.number(offset as i64);
                w.number(vbptr.into());
                w.number(slot.into());
                w.number(flags.into());
                self.ms_qualified_class(&mut w, class)?;
                w.byte(b'8');
            }
            S::BaseClassArray(class) => {
                w.put(b"??_R2");
                self.ms_qualified_class(&mut w, class)?;
                w.byte(b'8');
            }
            S::ClassHierarchy(class) => {
                w.put(b"??_R3");
                self.ms_qualified_class(&mut w, class)?;
                w.byte(b'8');
            }
            S::DefaultClosure(constructor) => {
                self.ms_member_helper(&mut w, b"??_F", constructor)?
            }
            S::VbaseDestructor(destructor) => self.ms_member_helper(&mut w, b"??_D", destructor)?,
            S::ScalarDeletingDestructor(function) => {
                self.ms_function(&mut w, function, EntryVariant::Deleting, b"?_G", None)?;
            }
            S::VectorDeletingDestructor(function) => {
                self.ms_function(&mut w, function, EntryVariant::Deleting, b"?_E", None)?;
            }
            S::Adjustor { function, adjustor } => {
                let variant = if function.destructor.get() {
                    EntryVariant::Deleting
                } else {
                    EntryVariant::Complete
                };
                self.ms_function(&mut w, function, variant, b"?_E", Some(adjustor))?;
            }
            S::VirtualCallThunk { class, offset } => {
                self.ms_virtual_call_thunk(&mut w, class, offset)?;
            }
            S::DynamicInitializer(variable) => self.ms_stub(&mut w, b"??__E", variable)?,
            S::AtExitDestructor(variable) => self.ms_stub(&mut w, b"??__F", variable)?,
            S::ThreadLocalGuard(variable) => {
                let (word, bit) = self.ms_thread_guard(variable);
                let owner = variable.base.owner.get();
                if word == 0 && self.ms_shared_local(variable) {
                    w.put(b"??__J");
                    self.ms_scopes(&mut w, owner, Some(&variable.base))?;
                    w.put(b"@5");
                    w.number(i64::from(self.ms_scope_number(&variable.base)));
                } else {
                    // Internal: only has to differ from the other guards.
                    w.put(format!("?$TLS{}@", word * 32 + bit).as_bytes());
                    self.ms_scopes(&mut w, owner, Some(&variable.base))?;
                    w.put(b"@4IA");
                }
            }
            S::ThreadSafeGuard(variable) => {
                // The guard's own name takes part in back-references.
                let number = self.ms_static_guard_number(variable);
                w.byte(b'?');
                w.source_name(format!("$TSS{number}").as_bytes());
                self.ms_scopes(&mut w, variable.base.owner.get(), Some(&variable.base))?;
                w.put(b"@4HA");
            }
        }
        Ok(ByteString::from_bytes(&w.finish())?)
    }

    pub(super) fn ms_virtual_call_thunk(
        &self,
        w: &mut MsWriter,
        class: &'u ClassEntity,
        offset: u64,
    ) -> Result<(), SymbolFailure> {
        w.put(b"??_9");
        self.ms_qualified_class(w, class)?;
        w.put(b"$B");
        w.number(offset as i64);
        w.put(b"AA");
        Ok(())
    }

    /// A type as RTTI and exception tables name it: `H`, `?AUS@@`, `PEBD`.
    pub fn ms_type_code(&self, ty: &'u SemanticType) -> Result<ByteString, SymbolFailure> {
        let mut w = MsWriter::default();
        let mode = match ty.unqualified_type().kind {
            SemanticTypeKind::Function | SemanticTypeKind::Array => Qualifiers::Argument,
            _ => Qualifiers::Result,
        };
        self.ms_type(&mut w, ty, mode)?;
        Ok(ByteString::from_bytes(&w.finish())?)
    }

    fn ms_table(
        &self,
        w: &mut MsWriter,
        prefix: &[u8],
        storage: &[u8],
        class: &'u ClassEntity,
        path: &[&'u ClassEntity],
    ) -> Result<(), SymbolFailure> {
        w.put(prefix);
        self.ms_qualified_class(w, class)?;
        w.put(storage);
        for &base in path {
            self.ms_qualified_class(w, base)?;
        }
        w.byte(b'@');
        Ok(())
    }

    /// The `void()` function that initializes or destroys a variable.
    fn ms_stub(
        &self,
        w: &mut MsWriter,
        prefix: &[u8],
        variable: &'u VariableEntity,
    ) -> Result<(), SymbolFailure> {
        w.put(prefix);
        let member = variable
            .base
            .owner
            .get()
            .is_some_and(|scope| scope.kind == ScopeKind::Class);
        if member {
            self.ms_variable_symbol(w, variable, variable.base.owner.get())?;
            w.put(b"@@");
        } else {
            self.ms_variable_name(w, variable)?;
            self.ms_scopes(w, variable.base.owner.get(), Some(&variable.base))?;
            w.byte(b'@');
        }
        w.put(b"YAXXZ");
        Ok(())
    }
}
