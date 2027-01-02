//! The `__declspec` attributes of a class: `dllimport` and `dllexport`, `uuid`
//! and `empty_bases`; and what `dllimport` says of other declarations.

use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_types_h::{Attribute, AttributeKind, Declarator};
use super::declaration_records_h::Specifiers;
use super::entity_records_h::{
    ClassEntity, Entity, EntityKind, kLayoutEmptyBases, kLayoutTrivialAbi,
};
use super::ir_symbol_model_h::{DLL_EXPORT, DLL_IMPORT};
use super::semantic_graph_h::{Scope, ScopeKind};
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, RefNode};

/// Whether the attributes of a declaration and of its declarator import what
/// it declares.
pub(crate) fn imports(
    declaration: Option<RefNode<'_, Attribute>>,
    declarator: Option<RefNode<'_, Declarator>>,
) -> bool {
    let own = declarator.and_then(|d| d.get().attributes.get());
    Analyzer::class_dll(declaration) | Analyzer::class_dll(own) == DLL_IMPORT
}

impl<'a> Analyzer<'a> {
    /// The layout flags the attributes ask for.
    fn layout_flags(mut list: Option<RefNode<'_, Attribute>>) -> u8 {
        let mut flags = 0;
        while let Some(attr) = list {
            flags |= match attr.kind {
                AttributeKind::EmptyBases => kLayoutEmptyBases,
                AttributeKind::TrivialAbi => kLayoutTrivialAbi,
                _ => 0,
            };
            list = attr.get().next.get();
        }
        flags
    }

    fn class_dll(mut list: Option<RefNode<'_, Attribute>>) -> u8 {
        let mut dll = 0;
        while let Some(attr) = list {
            dll |= match attr.kind {
                AttributeKind::DllImport => DLL_IMPORT,
                AttributeKind::DllExport => DLL_EXPORT,
                _ => 0,
            };
            list = attr.get().next.get();
        }
        dll
    }

    /// The specifiers of a declaration outside a class that `dllimport` makes
    /// `extern`: it has no storage class of its own.
    pub(super) fn import_specifiers<'s>(
        &self,
        specifiers: &Specifiers<'s>,
        scope: &Scope,
        declaration: Option<RefNode<'_, Attribute>>,
        declarator: Option<RefNode<'_, Declarator>>,
    ) -> Option<Specifiers<'s>> {
        let stored = specifiers.is_extern
            || specifiers.is_static
            || specifiers.is_typedef
            || specifiers.is_inline;
        if stored || scope.kind == ScopeKind::Class || !self.types_.windows() {
            return None;
        }
        imports(declaration, declarator).then_some(Specifiers {
            is_extern: true,
            ..*specifiers
        })
    }

    /// Gives an explicitly instantiated specialization the `dllimport` and
    /// `dllexport` its instantiation is written with.
    pub(super) fn instantiation_dll(
        &self,
        entity: GraphRef<'a, Entity>,
        list: Option<RefNode<'a, Attribute>>,
    ) -> Result<(), AnalyzerFailure> {
        let dll = Self::class_dll(list);
        if dll != 0 && self.types_.windows() {
            self.graph_
                .update_symbol_attributes(entity.as_ptr().cast_const(), |own| own.dll |= dll)?;
            if dll == DLL_EXPORT && entity.kind() == EntityKind::Class {
                self.dll_exports_.push(entity)?;
            }
        }
        Ok(())
    }

    /// Records a class's `__declspec(uuid(..))`; every declaration that
    /// has one gives the same.
    pub(super) fn note_uuid(
        &self,
        class: GraphRef<'a, Entity>,
        mut list: Option<RefNode<'_, Attribute>>,
    ) -> Result<(), AnalyzerFailure> {
        while let Some(attribute) = list {
            list = attribute.get().next.get();
            if attribute.kind != AttributeKind::Uuid || !self.types_.microsoft_abi() {
                continue;
            }
            let literal = attribute.expression.get().must();
            let spelling = literal
                .cast::<super::ast_expressions_h::LiteralExpr>()
                .get()
                .spelling
                .bytes();
            let Some(uuid) = ParseUuid(spelling) else {
                return Err(Self::error(
                    self,
                    attribute.location,
                    Message::new(c"uuid attribute contains a malformed UUID"),
                ));
            };
            let key = class.as_ptr().cast_const();
            let existing = self
                .graph_
                .update_symbol_attributes(key, |own| *own.uuid.get_or_insert(uuid))?;
            if existing != uuid {
                return Err(Self::error(
                    self,
                    attribute.location,
                    Message::new(c"uuid does not match the previous declaration"),
                ));
            }
        }
        Ok(())
    }

    /// Records the attributes a class definition is written with.
    pub(super) fn note_microsoft_attributes(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        list: Option<RefNode<'a, Attribute>>,
    ) -> Result<(), AnalyzerFailure> {
        let dll = Self::class_dll(list);
        if dll != 0 && self.types_.windows() {
            self.graph_
                .update_symbol_attributes(entity.as_ptr().cast_const().cast(), |own| {
                    own.dll |= dll
                })?;
            if dll == DLL_EXPORT {
                self.dll_exports_.push(entity.upcast().as_graph_ref())?;
            }
        }
        self.note_uuid(entity.upcast().as_graph_ref(), list)?;
        let asked = Self::layout_flags(list);
        if asked != 0 {
            let flags = &entity.as_ref().ms_layout_flags;
            flags.set(flags.get() | asked);
        }
        Ok(())
    }
}

/// The 16 bytes of a `_GUID`, from the literal `"xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"`,
/// braced or not.
fn ParseUuid(literal: &[u8]) -> Option<[u8; 16]> {
    let text = literal.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
    let text = match text.strip_prefix(b"{") {
        Some(text) => text.strip_suffix(b"}")?,
        None => text,
    };
    if text.len() != 36 {
        return None;
    }
    let mut digits = [0u8; 32];
    let mut count = 0;
    for (index, &byte) in text.iter().enumerate() {
        if matches!(index, 8 | 13 | 18 | 23) {
            if byte != b'-' {
                return None;
            }
            continue;
        }
        digits[count] = char::from(byte).to_digit(16)? as u8;
        count += 1;
    }
    let mut bytes: [u8; 16] = std::array::from_fn(|i| digits[2 * i] << 4 | digits[2 * i + 1]);
    // Data1, Data2 and Data3 are little-endian integers.
    bytes[..4].reverse();
    bytes[4..6].reverse();
    bytes[6..8].reverse();
    Some(bytes)
}
