//! The name and overload tables.
//!
//! Where a precompiled header can be saved, both keep 8-byte slots over entries
//! that never move ([`HashedEntries`]). Elsewhere a probe finds the name's key,
//! or the signature, in the slot and reads no entry for it.

use super::{FunctionList, NameEntry, Scope, Type};
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
#[cfg(all(windows, target_arch = "x86_64", not(miri)))]
pub(super) use compact::{NameRef, NameTable, OverloadTable};
#[cfg(not(all(windows, target_arch = "x86_64", not(miri))))]
pub(super) use wide::{NameRef, NameTable, OverloadTable};

#[cfg(all(windows, target_arch = "x86_64", not(miri)))]
mod compact {
    use super::*;
    use crate::compat::zeroed_slots::{EntryRef, HashedEntries};

    /// A scope's declarations of one name, under its key.
    #[derive(Clone, Copy)]
    struct NamedEntry<'g> {
        key: u64,
        entry: NameEntry<'g>,
    }

    /// The current declaration of one non-template function signature of a name.
    #[derive(Clone, Copy)]
    struct OverloadEntry<'g> {
        key: u64,
        signature: *const Type,
        node: Option<ArenaNode<'g, FunctionList>>,
    }

    const _: () = {
        assert!(size_of::<NamedEntry<'static>>() == urc_memory::host_layout(24, 40));
        assert!(size_of::<OverloadEntry<'static>>() == urc_memory::host_layout(16, 24));
    };

    /// A [`NameEntry`] of the name table, read and written in place.
    #[derive(Clone, Copy)]
    pub(in super::super) struct NameRef<'a, 'g>(EntryRef<'a, NamedEntry<'g>>);

    impl<'g> NameRef<'_, 'g> {
        #[inline(always)]
        pub(in super::super) fn index(self) -> u32 {
            self.0.index()
        }
        #[inline(always)]
        pub(in super::super) fn get(self) -> NameEntry<'g> {
            self.0.get().entry
        }
        #[inline(always)]
        pub(in super::super) fn set(self, entry: NameEntry<'g>) {
            let mut named = self.0.get();
            named.entry = entry;
            self.0.set(named);
        }
    }

    pub(in super::super) struct NameTable<'g>(HashedEntries<NamedEntry<'g>>);

    impl<'g> NameTable<'g> {
        #[inline]
        pub(in super::super) fn new(slots: usize) -> Result<Self, BadAlloc> {
            Ok(Self(HashedEntries::new(slots)?))
        }
        #[inline(always)]
        pub(in super::super) fn slots_len(&self) -> usize {
            self.0.slots_len()
        }
        #[inline]
        pub(in super::super) fn grow(&self) -> Result<(), BadAlloc> {
            self.0.grow()
        }
        #[inline]
        pub(in super::super) fn reserve_entries(&self, count: usize) -> Result<(), BadAlloc> {
            self.0.reserve_entries(count)
        }
        #[inline]
        pub(in super::super) fn get_or_insert_ref(
            &self,
            key: u64,
            hash: u64,
            _count: u32,
            entry: NameEntry<'g>,
        ) -> Result<(NameRef<'_, 'g>, bool), BadAlloc> {
            let (entry, inserted) = self.0.get_or_insert_ref(
                hash as u32,
                |named| named.key == key,
                NamedEntry { key, entry },
            )?;
            Ok((NameRef(entry), inserted))
        }
        #[inline(always)]
        pub(in super::super) fn at(&self, index: u32) -> NameEntry<'g> {
            self.0.at(index).entry
        }
        #[inline(always)]
        pub(in super::super) fn set_at(&self, index: u32, entry: NameEntry<'g>) {
            let mut named = self.0.at(index);
            named.entry = entry;
            self.0.set_at(index, named);
        }
        #[inline(always)]
        pub(in super::super) fn find_index(&self, key: u64, hash: u64) -> Option<u32> {
            self.0.find_index(hash as u32, |named| named.key == key)
        }
        /// The index and declarations of a key.
        #[inline(always)]
        pub(in super::super) fn find(&self, key: u64, hash: u64) -> Option<(u32, NameEntry<'g>)> {
            let (index, named) = self.0.find_entry(hash as u32, |named| named.key == key)?;
            Some((index, named.entry))
        }
    }

    pub(in super::super) struct OverloadTable<'g>(HashedEntries<OverloadEntry<'g>>);

    impl<'g> OverloadTable<'g> {
        #[inline]
        pub(in super::super) fn new(slots: usize) -> Result<Self, BadAlloc> {
            Ok(Self(HashedEntries::new(slots)?))
        }
        /// The index of the signature's entry, made if there is none.
        #[inline]
        pub(in super::super) fn ensure(
            &self,
            _scope: &'g Scope,
            _name_id: u32,
            key: u64,
            hash: u64,
            signature: *const Type,
        ) -> Result<u32, BadAlloc> {
            let (index, _) = self.0.get_or_insert(
                hash as u32,
                |overload| overload.key == key && overload.signature == signature,
                OverloadEntry {
                    key,
                    signature,
                    node: None,
                },
            )?;
            Ok(index)
        }
        #[inline]
        pub(in super::super) fn find_index(
            &self,
            _scope: &'g Scope,
            _name_id: u32,
            key: u64,
            hash: u64,
            signature: *const Type,
        ) -> Option<u32> {
            self.0.find_index(hash as u32, |overload| {
                overload.key == key && overload.signature == signature
            })
        }
        #[inline(always)]
        pub(in super::super) fn node(&self, index: u32) -> Option<ArenaNode<'g, FunctionList>> {
            self.0.at(index).node
        }
        #[inline(always)]
        pub(in super::super) fn set_node(
            &self,
            index: u32,
            node: Option<ArenaNode<'g, FunctionList>>,
        ) {
            let mut overload = self.0.at(index);
            overload.node = node;
            self.0.set_at(index, overload);
        }
    }
}

#[cfg(not(all(windows, target_arch = "x86_64", not(miri))))]
mod wide {
    use super::super::NameLookup;
    use super::super::lookup_cpp::Mix64;
    use super::*;
    use crate::compat::node::Must as _;
    use crate::compat::zeroed_slots::{
        KeyHash64, KeyedRef, MonotonicKeyedEntries, PowerOfTwoZeroedSlots, QuadSlot,
    };
    use std::{cell::Cell, ptr};

    struct MixKey64;
    impl KeyHash64 for MixKey64 {
        #[inline(always)]
        fn hash_key(key: u64) -> usize {
            Mix64(key) as usize
        }
    }

    type OverloadRow<'g> =
        QuadSlot<Option<&'g Scope>, u32, *const Type, Option<ArenaNode<'g, FunctionList>>>;
    const _: () = assert!(size_of::<OverloadRow<'static>>() == 4 * size_of::<usize>());

    pub(in super::super) type NameRef<'a, 'g> = KeyedRef<'a, NameEntry<'g>>;

    pub(in super::super) struct NameTable<'g>(MonotonicKeyedEntries<NameEntry<'g>>);

    impl<'g> NameTable<'g> {
        #[inline]
        pub(in super::super) fn new(slots: usize) -> Result<Self, BadAlloc> {
            Ok(Self(MonotonicKeyedEntries::new(slots)?))
        }
        #[inline(always)]
        pub(in super::super) fn slots_len(&self) -> usize {
            self.0.slots_len()
        }
        #[inline]
        pub(in super::super) fn grow(&self) -> Result<(), BadAlloc> {
            self.0.grow::<MixKey64>()
        }
        #[inline]
        pub(in super::super) fn reserve_entries(&self, count: usize) -> Result<(), BadAlloc> {
            self.0.reserve_entries(count)
        }
        #[inline]
        pub(in super::super) fn get_or_insert_ref(
            &self,
            key: u64,
            _hash: u64,
            count: u32,
            entry: NameEntry<'g>,
        ) -> Result<(NameRef<'_, 'g>, bool), BadAlloc> {
            self.0.get_or_insert_ref::<MixKey64>(key, count, entry)
        }
        #[inline(always)]
        pub(in super::super) fn at(&self, index: u32) -> NameEntry<'g> {
            self.0.at(index)
        }
        #[inline(always)]
        pub(in super::super) fn set_at(&self, index: u32, entry: NameEntry<'g>) {
            self.0.set_at(index, entry);
        }
        #[inline(always)]
        pub(in super::super) fn find_index(&self, key: u64, _hash: u64) -> Option<u32> {
            self.0.find_index::<MixKey64>(key)
        }
        /// The index and declarations of a key.
        #[inline(always)]
        pub(in super::super) fn find(&self, key: u64, _hash: u64) -> Option<(u32, NameEntry<'g>)> {
            self.0.find_entry::<MixKey64>(key)
        }
    }

    pub(in super::super) struct OverloadTable<'g> {
        slots: PowerOfTwoZeroedSlots<OverloadRow<'g>, false>,
        count: Cell<u32>,
    }

    impl<'g> OverloadTable<'g> {
        #[inline]
        pub(in super::super) fn new(slots: usize) -> Result<Self, BadAlloc> {
            Ok(Self {
                slots: PowerOfTwoZeroedSlots::new_power_of_two(slots)?,
                count: Cell::new(0),
            })
        }
        /// The index of the signature's row, made if there is none.
        #[inline]
        pub(in super::super) fn ensure(
            &self,
            scope: &'g Scope,
            name_id: u32,
            _key: u64,
            hash: u64,
            signature: *const Type,
        ) -> Result<u32, BadAlloc> {
            if self.count.get().wrapping_add(1).wrapping_mul(2) as usize > self.slots.len() {
                let new_len = self.slots.len() * 2;
                let count = self.slots.grow_rehash(new_len, |slot| {
                    let key = NameLookup::key_of_id(slot.first.must(), slot.second);
                    Mix64(key ^ Mix64(slot.third.addr() as u64)) as usize
                })?;
                self.count.set(count);
            }
            let slots = self.slots.probe_window();
            let mask = self.slots.mask() as u64;
            let mut index = hash & mask;
            loop {
                let row = slots.copy_at(index as usize);
                let Some(row_scope) = row.first else {
                    break;
                };
                if ptr::eq(row_scope, scope) && row.second == name_id && row.third == signature {
                    return Ok(index as u32);
                }
                index = index.wrapping_add(1) & mask;
            }
            self.count.set(self.count.get().wrapping_add(1));
            slots.set_at(
                index as usize,
                QuadSlot::new(Some(scope), name_id, signature, None),
            );
            Ok(index as u32)
        }
        #[inline]
        pub(in super::super) fn find_index(
            &self,
            scope: &'g Scope,
            name_id: u32,
            _key: u64,
            hash: u64,
            signature: *const Type,
        ) -> Option<u32> {
            let slots = self.slots.probe_window();
            let mask = self.slots.mask() as u64;
            let mut index = hash & mask;
            loop {
                let row = slots.copy_at(index as usize);
                let row_scope = row.first?;
                if ptr::eq(row_scope, scope) && row.second == name_id && row.third == signature {
                    return Some(index as u32);
                }
                index = index.wrapping_add(1) & mask;
            }
        }
        #[inline(always)]
        pub(in super::super) fn node(&self, index: u32) -> Option<ArenaNode<'g, FunctionList>> {
            self.slots.probe_window().copy_at(index as usize).fourth
        }
        #[inline(always)]
        pub(in super::super) fn set_node(
            &self,
            index: u32,
            node: Option<ArenaNode<'g, FunctionList>>,
        ) {
            let slots = self.slots.probe_window();
            let mut row = slots.copy_at(index as usize);
            row.fourth = node;
            slots.set_at(index as usize, row);
        }
    }
}
