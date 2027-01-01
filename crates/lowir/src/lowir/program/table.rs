//! Records that several threads read while each adds its own.

use super::Function;
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::owned::Owned;
use crate::compat::{BadAlloc, vector};
use std::iter::Chain;
use std::ops::{Index, IndexMut, Range};
use std::slice::Iter;
use std::sync::Arc;

/// A program's records of one kind: a vector, except while several threads
/// work on the program. Then the records there were lie in one vector that
/// all their copies of the program read, and each copy holds what was added
/// since.
///
/// A place of the vector costs what it costs in a `Vec`: only one that is
/// not there leads to the shared records.
pub struct Table<T> {
    own: Vec<T>,
    shared: Option<Box<Layers<T>>>,
}

/// All records of a table in their order.
pub type Records<'a, T> = Chain<Iter<'a, T>, Iter<'a, T>>;

struct Layers<T> {
    below: Arc<Vec<T>>,
    added: Vec<T>,
    /// Records that stand for shared ones here. Only the table that shared
    /// them may have some.
    replaced: Vec<(usize, T)>,
    owner: bool,
}

impl<T: Copy> Default for Table<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> From<Vec<T>> for Table<T> {
    fn from(own: Vec<T>) -> Self {
        Self { own, shared: None }
    }
}

impl<T: Copy> Table<T> {
    pub const fn new() -> Self {
        Self {
            own: Vec::new(),
            shared: None,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        match &self.shared {
            None => self.own.len(),
            Some(layers) => layers.below.len() + layers.added.len(),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn get(&self, at: usize) -> Option<&T> {
        match &self.shared {
            None => self.own.get(at),
            Some(layers) => {
                if !layers.replaced.is_empty()
                    && let Some((_, record)) =
                        layers.replaced.iter().find(|&&(place, _)| place == at)
                {
                    return Some(record);
                }
                let below = layers.below.len();
                if at < below {
                    Some(&layers.below[at])
                } else {
                    layers.added.get(at - below)
                }
            }
        }
    }

    #[inline]
    pub fn iter(&self) -> Records<'_, T> {
        match &self.shared {
            None => self.own.iter().chain([].iter()),
            Some(layers) => {
                assert!(layers.replaced.is_empty());
                layers.below.iter().chain(layers.added.iter())
            }
        }
    }

    /// The index of a record this table gave out.
    #[inline]
    pub fn place_of(&self, record: &T) -> usize {
        let place = match &self.shared {
            None => self.own.element_offset(record),
            Some(layers) => (layers.below.element_offset(record)).or_else(|| {
                let place = layers.added.element_offset(record);
                let replaced =
                    |(at, other): &(usize, T)| std::ptr::eq(other, record).then_some(*at);
                (place.map(|place| layers.below.len() + place))
                    .or_else(|| layers.replaced.iter().find_map(replaced))
            }),
        };
        place.expect("a record of the table")
    }

    /// Whether there is room for a record, if only for later ones.
    pub fn has_storage(&self) -> bool {
        self.own.capacity() != 0
            || (self.shared.as_ref())
                .is_some_and(|layers| layers.below.capacity() != 0 || layers.added.capacity() != 0)
    }

    /// The records' vector, which there is while no thread shares them.
    #[inline]
    pub fn as_vec(&self) -> &Vec<T> {
        assert!(self.shared.is_none(), "the vector of a shared table");
        &self.own
    }

    #[inline]
    pub fn as_mut_vec(&mut self) -> &mut Vec<T> {
        assert!(self.shared.is_none(), "the vector of a shared table");
        &mut self.own
    }

    #[inline]
    pub fn clear(&mut self) {
        self.as_mut_vec().clear();
    }

    #[inline]
    pub fn truncate(&mut self, len: usize) {
        self.as_mut_vec().truncate(len);
    }

    #[inline]
    pub fn retain(&mut self, f: impl FnMut(&T) -> bool) {
        self.as_mut_vec().retain(f);
    }

    #[inline]
    pub fn last(&self) -> Option<&T> {
        let len = self.len();
        len.checked_sub(1).and_then(|at| self.get(at))
    }

    /// Adds a record at the end.
    #[inline]
    pub fn add(&mut self, record: T) -> Result<(), BadAlloc> {
        let end = match &mut self.shared {
            None => &mut self.own,
            Some(layers) => &mut layers.added,
        };
        vector::push(end, record)
    }

    #[inline]
    pub fn extend_from_slice(&mut self, records: &[T]) -> Result<(), BadAlloc> {
        let end = match &mut self.shared {
            None => &mut self.own,
            Some(layers) => &mut layers.added,
        };
        vector::insert_copy(end, records)
    }

    pub fn push(&mut self, record: T) {
        self.add(record).expect("memory for a record");
    }

    #[inline]
    fn layer(&self, at: usize) -> Option<&T> {
        let layers = self.shared.as_ref()?;
        if !layers.replaced.is_empty()
            && let Some((_, record)) = layers.replaced.iter().find(|&&(place, _)| place == at)
        {
            return Some(record);
        }
        let below = layers.below.len();
        if at < below {
            Some(&layers.below[at])
        } else {
            layers.added.get(at - below)
        }
    }

    #[cold]
    #[inline(never)]
    fn layer_mut(&mut self, at: usize) -> &mut T {
        let layers = self.shared.as_mut().expect("a record of the table");
        let Some(&record) = layers.below.get(at) else {
            return &mut layers.added[at - layers.below.len()];
        };
        assert!(layers.owner, "a change of a record that threads share");
        let known = layers.replaced.iter().position(|&(place, _)| place == at);
        let known = known.unwrap_or_else(|| {
            layers.replaced.push((at, record));
            layers.replaced.len() - 1
        });
        &mut layers.replaced[known].1
    }

    #[cold]
    #[inline(never)]
    fn layer_range(&self, range: Range<usize>) -> &[T] {
        let layers = self.shared.as_ref().expect("records of the table");
        assert!(layers.replaced.is_empty());
        let below = layers.below.len();
        // Records that belong together were added together.
        if range.end <= below {
            &layers.below[range]
        } else {
            &layers.added[range.start - below..range.end - below]
        }
    }

    /// Lets other tables read the records there are from now on.
    pub(super) fn share(&mut self) {
        assert!(self.shared.is_none());
        self.shared = Some(Box::new(Layers {
            below: Arc::new(std::mem::take(&mut self.own)),
            added: Vec::new(),
            replaced: Vec::new(),
            owner: true,
        }));
    }

    /// Another table over the shared records, without added ones.
    pub(super) fn over(&self) -> Self {
        let layers = self.shared.as_ref().expect("a shared table");
        Self {
            own: Vec::new(),
            shared: Some(Box::new(Layers {
                below: Arc::clone(&layers.below),
                added: Vec::new(),
                replaced: Vec::new(),
                owner: false,
            })),
        }
    }

    /// One vector again, once no other table reads the shared records.
    pub(super) fn settle(&mut self) {
        let Some(layers) = self.shared.take() else {
            return;
        };
        let below = Arc::try_unwrap(layers.below);
        self.own = below.unwrap_or_else(|_| panic!("a copy of the program is left"));
        for (at, record) in layers.replaced {
            self.own[at] = record;
        }
        self.own.extend(layers.added);
    }

    /// What was added since the records were shared.
    pub(super) fn added(&self) -> &[T] {
        self.shared.as_ref().map_or(&[], |layers| &layers.added)
    }

    /// Forgets all but the first `count` added records.
    pub(super) fn keep_added(&mut self, count: usize) {
        if let Some(layers) = &mut self.shared {
            layers.added.truncate(count);
        }
    }

    /// Whether shared records have others in their place here.
    pub(super) fn replaces(&self) -> bool {
        (self.shared.as_ref()).is_some_and(|layers| !layers.replaced.is_empty())
    }
}

impl<T: Copy + PartialEq> Table<T> {
    /// Sets entry `at` to `value`, growing with `fill` if needed. Allowed on
    /// any thread copy for tables synchronized outside `differs_from_copies`
    /// (such as `symbol_by_name` and `read_only_functions`); restoring an entry
    /// to its shared value removes its overlay record.
    #[inline]
    pub fn set_overlaid(&mut self, at: usize, value: T, fill: T) -> Result<(), BadAlloc> {
        match &mut self.shared {
            None => {
                if at >= self.own.len() {
                    vector::resize(&mut self.own, at + 1, fill)?;
                }
                self.own[at] = value;
                Ok(())
            }
            Some(layers) => {
                let below = layers.below.len();
                if at < below {
                    if layers.below[at] == value {
                        if let Some(pos) =
                            layers.replaced.iter().position(|&(place, _)| place == at)
                        {
                            layers.replaced.swap_remove(pos);
                        }
                    } else if let Some((_, record)) = layers
                        .replaced
                        .iter_mut()
                        .find(|&&mut (place, _)| place == at)
                    {
                        *record = value;
                    } else {
                        vector::push(&mut layers.replaced, (at, value))?;
                    }
                } else {
                    let idx = at - below;
                    if idx >= layers.added.len() {
                        vector::resize(&mut layers.added, idx + 1, fill)?;
                    }
                    layers.added[idx] = value;
                }
                Ok(())
            }
        }
    }

    /// Resets entry `at` back to `value` without allocating (the entry was
    /// already written within bounds).
    pub(super) fn reset_overlaid(&mut self, at: usize, value: T) {
        match &mut self.shared {
            None => {
                if at < self.own.len() {
                    self.own[at] = value;
                }
            }
            Some(layers) => {
                let below = layers.below.len();
                if at < below {
                    if layers.below[at] == value {
                        if let Some(pos) =
                            layers.replaced.iter().position(|&(place, _)| place == at)
                        {
                            layers.replaced.swap_remove(pos);
                        }
                    } else if let Some((_, record)) = layers
                        .replaced
                        .iter_mut()
                        .find(|&&mut (place, _)| place == at)
                    {
                        *record = value;
                    }
                } else if let Some(slot) = layers.added.get_mut(at - below) {
                    *slot = value;
                }
            }
        }
    }
}

impl<T: Copy> Index<usize> for Table<T> {
    type Output = T;

    #[inline]
    fn index(&self, at: usize) -> &T {
        match &self.shared {
            None => &self.own[at],
            Some(layers) => {
                if !layers.replaced.is_empty()
                    && let Some((_, record)) =
                        layers.replaced.iter().find(|&&(place, _)| place == at)
                {
                    return record;
                }
                let below = layers.below.len();
                if at < below {
                    &layers.below[at]
                } else {
                    &layers.added[at - below]
                }
            }
        }
    }
}

impl<T: Copy> IndexMut<usize> for Table<T> {
    #[inline]
    fn index_mut(&mut self, at: usize) -> &mut T {
        // The place is looked up twice only where the first look fails.
        if at < self.own.len() {
            &mut self.own[at]
        } else {
            self.layer_mut(at)
        }
    }
}

impl<T: Copy> Index<Range<usize>> for Table<T> {
    type Output = [T];

    #[inline]
    fn index(&self, range: Range<usize>) -> &[T] {
        match &self.shared {
            None => &self.own[range],
            Some(layers) => {
                assert!(layers.replaced.is_empty());
                let below = layers.below.len();
                if range.end <= below {
                    &layers.below[range]
                } else {
                    &layers.added[range.start - below..range.end - below]
                }
            }
        }
    }
}

impl<'a, T: Copy> IntoIterator for &'a Table<T> {
    type Item = &'a T;
    type IntoIter = Records<'a, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// An optional part of a program, which all its copies read while several
/// threads work on the program. Nothing changes it then.
pub struct Part<T> {
    own: NullableOwned<T>,
    shared: Option<Arc<NullableOwned<T>>>,
}

impl<T> Default for Part<T> {
    fn default() -> Self {
        Self {
            own: NullableOwned::default(),
            shared: None,
        }
    }
}

impl<T> Part<T> {
    #[inline]
    pub fn get(&self) -> Option<&T> {
        match &self.shared {
            None => self.own.get(),
            Some(shared) => shared.get(),
        }
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.get().is_none()
    }

    #[inline]
    pub fn get_mut(&mut self) -> Option<&mut T> {
        assert!(self.shared.is_none(), "a change of a shared part");
        self.own.get_mut()
    }

    pub fn reset(&mut self, part: Option<Owned<T>>) {
        assert!(self.shared.is_none(), "a change of a shared part");
        self.own.reset(part);
    }

    pub(super) fn share(&mut self) {
        if !self.own.is_null() {
            self.shared = Some(Arc::new(std::mem::take(&mut self.own)));
        }
    }

    pub(super) fn over(&self) -> Self {
        Self {
            own: NullableOwned::default(),
            shared: self.shared.clone(),
        }
    }

    pub(super) fn settle(&mut self) {
        if let Some(shared) = self.shared.take() {
            let own = Arc::try_unwrap(shared);
            self.own = own.unwrap_or_else(|_| panic!("a copy of the program is left"));
        }
    }
}

/// A program's functions: a plain vector when unshared, and a zero-copy
/// `Arc<Vec<Function>>` layer (with all bodies moved to [`super::Phase`]) while
/// several threads visit functions side by side. Each thread holds at most one
/// `active` function body at a time between `begin_visit` and `end_visit`.
pub struct FunctionTable {
    own: Vec<Function>,
    shared: Option<Box<FunctionLayers>>,
}

struct FunctionLayers {
    below: Arc<Vec<Function>>,
    added: Vec<Function>,
    /// Per-thread mutable overlays for indices `< below.len()` (the visited
    /// function, any temporarily folded callee body, or owner metadata edits).
    overlays: Vec<(usize, Function)>,
    owner: bool,
}

impl FunctionLayers {
    #[inline]
    fn metadata_differs(a: &Function, b: &Function) -> bool {
        a.signature != b.signature
            || a.location.file != b.location.file
            || a.location.line != b.location.line
            || a.location.column != b.location.column
            || a.location.scope != b.location.scope
    }
}

impl Default for FunctionTable {
    fn default() -> Self {
        Self::new()
    }
}

impl FunctionTable {
    pub const fn new() -> Self {
        Self {
            own: Vec::new(),
            shared: None,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        match &self.shared {
            None => self.own.len(),
            Some(layers) => layers.below.len() + layers.added.len(),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn get(&self, at: usize) -> Option<&Function> {
        match &self.shared {
            None => self.own.get(at),
            Some(layers) => {
                for (place, func) in &layers.overlays {
                    if *place == at {
                        return Some(func);
                    }
                }
                let below = layers.below.len();
                if at < below {
                    Some(&layers.below[at])
                } else {
                    layers.added.get(at - below)
                }
            }
        }
    }

    #[inline]
    pub fn iter(&self) -> Records<'_, Function> {
        match &self.shared {
            None => self.own.iter().chain([].iter()),
            Some(layers) => {
                assert!(layers.overlays.is_empty());
                layers.below.iter().chain(layers.added.iter())
            }
        }
    }

    #[inline]
    pub fn as_vec(&self) -> &Vec<Function> {
        assert!(
            self.shared.is_none(),
            "the vector of a shared function table"
        );
        &self.own
    }

    #[inline]
    pub fn as_mut_vec(&mut self) -> &mut Vec<Function> {
        assert!(
            self.shared.is_none(),
            "the vector of a shared function table"
        );
        &mut self.own
    }

    #[inline]
    pub fn reserve_one(&mut self) -> Result<(), BadAlloc> {
        let end = match &mut self.shared {
            None => &mut self.own,
            Some(layers) => &mut layers.added,
        };
        vector::reserve_one(end)
    }

    #[inline]
    pub fn add(&mut self, function: Function) -> Result<(), BadAlloc> {
        let end = match &mut self.shared {
            None => &mut self.own,
            Some(layers) => &mut layers.added,
        };
        vector::push(end, function)
    }

    pub fn push(&mut self, function: Function) {
        self.add(function).expect("memory for a function");
    }

    /// Releases a temporary thread-local overlay for `at` if its body is empty
    /// and its metadata matches the shared table.
    #[inline]
    pub fn release_if_empty(&mut self, at: usize) {
        let Some(layers) = &mut self.shared else {
            return;
        };
        if let Some(pos) = layers.overlays.iter().position(|&(place, _)| place == at) {
            let func = &layers.overlays[pos].1;
            if func.body.is_null() && !FunctionLayers::metadata_differs(func, &layers.below[at]) {
                layers.overlays.swap_remove(pos);
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn layer(&self, at: usize) -> Option<&Function> {
        let layers = self.shared.as_ref()?;
        if !layers.overlays.is_empty()
            && let Some((_, func)) = layers.overlays.iter().find(|&&(place, _)| place == at)
        {
            return Some(func);
        }
        match layers.below.get(at) {
            None => layers.added.get(at - layers.below.len()),
            found => found,
        }
    }

    #[cold]
    #[inline(never)]
    fn layer_mut(&mut self, at: usize) -> &mut Function {
        let layers = self.shared.as_mut().expect("a function of the table");
        if let Some(pos) = layers.overlays.iter().position(|&(place, _)| place == at) {
            return &mut layers.overlays[pos].1;
        }
        let Some(orig) = layers.below.get(at) else {
            return &mut layers.added[at - layers.below.len()];
        };
        layers.overlays.push((
            at,
            Function {
                signature: orig.signature,
                location: orig.location,
                body: NullableOwned::default(),
            },
        ));
        let last = layers.overlays.len() - 1;
        &mut layers.overlays[last].1
    }

    /// Shares the functions across threads. All bodies must already be moved out.
    pub(super) fn share(&mut self) {
        assert!(self.shared.is_none());
        debug_assert!(self.own.iter().all(|f| f.body.is_null()));
        self.shared = Some(Box::new(FunctionLayers {
            below: Arc::new(std::mem::take(&mut self.own)),
            added: Vec::new(),
            overlays: Vec::new(),
            owner: true,
        }));
    }

    /// Another zero-copy view over the shared functions.
    pub(super) fn over(&self) -> Self {
        let layers = self.shared.as_ref().expect("a shared function table");
        Self {
            own: Vec::new(),
            shared: Some(Box::new(FunctionLayers {
                below: Arc::clone(&layers.below),
                added: Vec::new(),
                overlays: Vec::new(),
                owner: false,
            })),
        }
    }

    /// Installs the body of the active function for this thread's visit.
    pub(super) fn activate(&mut self, at: usize, body: NullableOwned<super::FunctionBody>) {
        let layers = self.shared.as_mut().expect("a shared function table");
        if let Some((_, func)) = layers
            .overlays
            .iter_mut()
            .find(|&&mut (place, _)| place == at)
        {
            func.body = body;
            return;
        }
        if at < layers.below.len() {
            let base = &layers.below[at];
            layers.overlays.push((
                at,
                Function {
                    signature: base.signature,
                    location: base.location,
                    body,
                },
            ));
        } else {
            layers.added[at - layers.below.len()].body = body;
        }
    }

    /// Removes the active function's body at the end of a visit, preserving any
    /// owner metadata update on the function record.
    pub(super) fn deactivate(&mut self, at: usize) -> NullableOwned<super::FunctionBody> {
        let layers = self.shared.as_mut().expect("a shared function table");
        if at < layers.below.len() {
            let pos = layers
                .overlays
                .iter()
                .position(|&(place, _)| place == at)
                .expect("an active visit");
            let body = std::mem::take(&mut layers.overlays[pos].1.body);
            let orig = &layers.below[at];
            if FunctionLayers::metadata_differs(&layers.overlays[pos].1, orig) {
                assert!(layers.owner, "a change of a function that threads share");
            } else {
                layers.overlays.swap_remove(pos);
            }
            body
        } else {
            std::mem::take(&mut layers.added[at - layers.below.len()].body)
        }
    }

    /// Reclaims the single vector once no other thread holds a copy.
    pub(super) fn settle(&mut self) {
        let Some(layers) = self.shared.take() else {
            return;
        };
        let below = Arc::try_unwrap(layers.below);
        self.own = below.unwrap_or_else(|_| panic!("a copy of the program is left"));
        for (at, func) in layers.overlays {
            assert!(
                func.body.is_null(),
                "an active function body was not deactivated"
            );
            self.own[at].signature = func.signature;
            self.own[at].location = func.location;
        }
        self.own.extend(layers.added);
    }

    pub(super) fn added(&self) -> &[Function] {
        self.shared.as_ref().map_or(&[], |layers| &layers.added)
    }

    pub(super) fn keep_added(&mut self, count: usize) {
        if let Some(layers) = &mut self.shared {
            layers.added.truncate(count);
        }
    }

    pub(super) fn replaces(&self) -> bool {
        (self.shared.as_ref()).is_some_and(|layers| {
            layers
                .overlays
                .iter()
                .any(|(at, func)| FunctionLayers::metadata_differs(func, &layers.below[*at]))
        })
    }
}

impl Index<usize> for FunctionTable {
    type Output = Function;

    #[inline]
    fn index(&self, at: usize) -> &Function {
        match &self.shared {
            None => &self.own[at],
            Some(layers) => {
                for (place, func) in &layers.overlays {
                    if *place == at {
                        return func;
                    }
                }
                let below = layers.below.len();
                if at < below {
                    &layers.below[at]
                } else {
                    &layers.added[at - below]
                }
            }
        }
    }
}

impl IndexMut<usize> for FunctionTable {
    #[inline]
    fn index_mut(&mut self, at: usize) -> &mut Function {
        if at < self.own.len() {
            &mut self.own[at]
        } else {
            self.layer_mut(at)
        }
    }
}

impl<'a> IntoIterator for &'a FunctionTable {
    type Item = &'a Function;
    type IntoIter = Records<'a, Function>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
