//! The type traits about how objects lie in storage: layout-compatible types,
//! pointer-interconvertible bases and implicit-lifetime types.
use super::aggregates_h::IsAggregateClass;
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::conversions_h::IsScalar;
use super::entity_records_h::{ClassEntity, DataMember, EntityKind};
use super::semantic_graph_h::Scope;
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::small_list_h::SmallList;
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::cpp_try;
use crate::compat::node::Must as _;
use std::ptr;

type Members<'a> = SmallList<&'a DataMember, 16>;

fn class_of(ty: &Type) -> Option<&ClassEntity> {
    ty.unqualified_type().class_entity()
}

fn is_union(entity: &ClassEntity) -> bool {
    entity.key.get() == TokenKind::KW_UNION
}

fn data_members<'a>(
    entity: &'a ClassEntity,
    members: &mut Members<'a>,
) -> Result<(), AnalyzerFailure> {
    let mut next = entity.members.get();
    while let Some(member) = next {
        if member.variable.get().must().kind() == EntityKind::Variable {
            cpp_try!(members.push(member));
        }
        next = member.next.get();
    }
    Ok(())
}

/// The class of a standard-layout hierarchy that declares its data members,
/// at most one by the definition of standard layout.
fn member_class(entity: &ClassEntity) -> Option<&ClassEntity> {
    let mut next = entity.members.get();
    while let Some(member) = next {
        if member.variable.get().must().kind() == EntityKind::Variable {
            return Some(entity);
        }
        next = member.next.get();
    }
    let mut next = entity.bases.get();
    while let Some(base) = next {
        let found = base
            .entity()
            .r#type
            .get()
            .and_then(class_of)
            .and_then(member_class);
        if found.is_some() {
            return found;
        }
        next = base.next.get();
    }
    None
}

impl<'a> Analyzer<'a> {
    /// C++20 [basic.types] and [class.mem]: the same type, enumerations of one
    /// underlying type, or standard-layout classes whose members pair up.
    pub(super) fn layout_compatible(
        &self,
        first: &'a Type,
        second: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        cpp_try!(Self::check_stack(self, 0));
        let (first, second) = (first.unqualified_type(), second.unqualified_type());
        if ptr::eq(first.canonical.ptr(), second.canonical.ptr()) {
            return Ok(true);
        }
        if first.kind == TypeKind::Enum && second.kind == TypeKind::Enum {
            let underlying = |ty: &'a Type| {
                ty.enum_entity()
                    .and_then(|entity| entity.underlying.get())
                    .map(|underlying| underlying.unqualified_type().canonical.ptr())
            };
            let found = underlying(first);
            return Ok(found.is_some() && found == underlying(second));
        }
        let (Some(first_class), Some(second_class)) = (class_of(first), class_of(second)) else {
            return Ok(false);
        };
        if is_union(first_class) != is_union(second_class)
            || !cpp_try!(self.standard_layout(first))
            || !cpp_try!(self.standard_layout(second))
        {
            return Ok(false);
        }
        let mut ours = Members::new();
        let mut theirs = Members::new();
        for (class, members) in [(first_class, &mut ours), (second_class, &mut theirs)] {
            if let Some(class) = member_class(class) {
                cpp_try!(data_members(class, members));
            }
        }
        let (ours, theirs) = (ours.as_slice(), theirs.as_slice());
        if ours.len() != theirs.len() {
            return Ok(false);
        }
        if !is_union(first_class) {
            for (&one, &other) in ours.iter().zip(theirs) {
                if one.offset.get() != other.offset.get()
                    || !cpp_try!(self.members_compatible(one, other))
                {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        // Union members pair up in any order, each one once.
        let mut taken = SmallList::<bool, 16>::new();
        for _ in theirs {
            cpp_try!(taken.push(false));
        }
        'members: for &one in ours {
            for (at, &other) in theirs.iter().enumerate() {
                if !taken.as_slice()[at] && cpp_try!(self.members_compatible(one, other)) {
                    taken.as_mut_slice()[at] = true;
                    continue 'members;
                }
            }
            return Ok(false);
        }
        Ok(true)
    }

    fn members_compatible(
        &self,
        one: &'a DataMember,
        other: &'a DataMember,
    ) -> Result<bool, AnalyzerFailure> {
        if one.bit_field.get() != other.bit_field.get()
            || (one.bit_field.get() && one.width.get() != other.width.get())
            || one.overlapping.get()
            || other.overlapping.get()
        {
            return Ok(false);
        }
        self.layout_compatible(
            one.variable.get().must().r#type.get().must(),
            other.variable.get().must().r#type.get().must(),
        )
    }

    /// Whether a pointer to an object of `derived` is one to its `base`.
    pub(super) fn interconvertible_base(
        &self,
        base: &'a Type,
        derived: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        let (Some(base_class), Some(derived_class)) = (class_of(base), class_of(derived)) else {
            return Ok(false);
        };
        if base.is_reference()
            || derived.is_reference()
            || is_union(base_class)
            || is_union(derived_class)
        {
            return Ok(false);
        }
        if ptr::eq(base_class, derived_class) {
            return Ok(true);
        }
        Ok(cpp_try!(self.standard_layout(derived))
            && cpp_try!(
                self.conversions()
                    .is_base_of(Some(base_class), Some(derived_class))
            ))
    }

    /// C++23 [basic.types]: a type whose objects storage can begin.
    pub(super) fn implicit_lifetime(
        &self,
        ty: &'a Type,
        location: u32,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        if ty.is_reference() {
            return Ok(false);
        }
        let bare = ty.unqualified_type();
        if ty.kind == TypeKind::Array || IsScalar(bare) || bare.kind == TypeKind::Vector {
            return Ok(true);
        }
        let Some(entity) = class_of(ty) else {
            return Ok(false);
        };
        if !cpp_try!(self.require_complete(Some(entity))) {
            return Ok(false);
        }
        let user_destructor = entity
            .destructor
            .get()
            .is_some_and(|destructor| !destructor.implicit.get() && !destructor.defaulted.get());
        if IsAggregateClass(entity) && !user_destructor {
            return Ok(true);
        }
        let (mut nothrow, mut trivial) = (false, false);
        if !cpp_try!(self.trait_destructible(ty, location, scope, &mut nothrow, &mut trivial))
            || !trivial
        {
            return Ok(false);
        }
        let constant = cpp_try!(self.types_.qualified(bare, kConst));
        let const_ref = cpp_try!(self.types_.reference(constant, false));
        let rvalue_ref = cpp_try!(self.types_.reference(bare, true));
        let arguments: [&[&'a Type]; 3] = [&[], &[const_ref], &[rvalue_ref]];
        for arguments in arguments {
            trivial = false;
            if cpp_try!(self.trait_constructible(
                ty,
                arguments,
                location,
                scope,
                &mut nothrow,
                &mut trivial,
            )) && trivial
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
