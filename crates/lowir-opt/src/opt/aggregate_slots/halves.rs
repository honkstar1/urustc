use super::super::scalar_fold_h::normalize_integer;
use super::*;

/// The words of one slot, by eightbyte.
#[derive(Clone, Copy, Default, PartialEq)]
struct Words {
    /// Moved whole somewhere, and read or written by its halves elsewhere.
    parted: u128,
    /// Used in a way that two halves cannot serve.
    refused: u128,
    /// Worth more as two values than as one.
    better: u128,
}

impl SlotFacts {
    /// Whether nothing takes the slot apart.
    fn stays_whole(&self) -> bool {
        !self.candidate.get() || self.call_written && self.copied_out
    }
}

impl Words {
    /// What is known of the words in `covered`, as of words that start at
    /// `to` instead of `from`.
    fn moved(self, covered: u128, from: u64, to: u64) -> Self {
        let shift = |mask: u128| {
            let mask = mask & covered;
            if to >= from {
                mask.checked_shl((to - from) as u32).unwrap_or(0)
            } else {
                mask.checked_shr((from - to) as u32).unwrap_or(0)
            }
        };
        Self {
            parted: shift(self.parted),
            refused: shift(self.refused),
            better: shift(self.better),
        }
    }

    fn learn(&mut self, other: Self) {
        self.parted |= other.parted;
        self.refused |= other.refused;
        self.better |= other.better;
    }
}

/// A store to one half of a word.
#[derive(Clone, Copy)]
struct HalfStore {
    slot: SlotId,
    word: u32,
    block: BlockId,
    high: bool,
    /// The block of the store makes the value.
    made_here: bool,
}

/// The eightbytes from `first` to `end`, as far as a mask goes.
fn words_between(first: u64, end: u64) -> u128 {
    let below = |word: u64| {
        if word >= u64::from(kMaxFields) {
            u128::MAX
        } else {
            (1 << word) - 1
        }
    };
    below(end.div_ceil(8)) & !below(first / 8)
}

fn is_half(f: &Field) -> bool {
    matches!(
        f.r#type.kind(),
        TypeKind::I32 | TypeKind::U32 | TypeKind::F32
    ) && f.offset.is_multiple_of(4)
}

fn is_word(f: &Field) -> bool {
    f.r#type.kind() == TypeKind::I64 && f.offset.is_multiple_of(8)
}

fn words_parted(facts: &SlotFacts) -> u128 {
    let whole = facts
        .wholes
        .iter()
        .filter(|whole| whole.0 / 8 < u64::from(kMaxFields));
    let whole = whole.fold(0, |words, whole| words | 1u128 << (whole.0 / 8));
    if whole == 0 || !facts.candidate.get() {
        return 0;
    }
    let halves = facts.fields.iter().filter(|f| is_half(f));
    halves.fold(0, |words, f| {
        words | whole & words_between(f.offset, f.offset + 4)
    })
}

/// The words that are moved whole somewhere, while a copy out of the slot
/// begins or ends in the middle of them. (A copy into it alone is no reason:
/// a slot that is then handed on whole is best built where it goes.)
fn words_cut(facts: &SlotFacts) -> u128 {
    if !facts.candidate.get() {
        return 0;
    }
    let cuts = (facts.reads.iter()).flat_map(|&(first, end)| [first, end]);
    let cut = cuts
        .filter(|at| at % 8 == 4)
        .fold(0, |words, at| words | words_between(at, at + 1));
    let whole = facts.fields.iter().filter(|f| cut != 0 && is_word(f));
    whole.fold(0, |words, f| {
        words | cut & words_between(f.offset, f.offset + 8)
    })
}

/// How large an object is that is taken apart because of where it is copied.
const SHIFTED_BYTES: u64 = 64;

/// Whether `copy` moves a small object from the start of an eightbyte to the
/// middle of one, or the other way. The eightbytes of one side are none on the
/// other, but their halves are halves on both.
fn shifts_words(copy: &SlotCopy) -> bool {
    let (x, y) = (copy.from.offset, copy.to.offset);
    copy.bytes <= SHIFTED_BYTES
        && (x | y | copy.bytes as i64) % 4 == 0
        && x >= 0
        && y >= 0
        && (x ^ y) % 8 != 0
}

/// How far into a slot loose words are looked for.
const LOOSE_BYTES: i64 = 512;

/// The offsets, by fours, of the values of eight bytes that cover a half.
fn words_over_halves(facts: &SlotFacts) -> u128 {
    if !facts.candidate.get() || !facts.indexed.is_empty() {
        return 0;
    }
    let (mut wholes, mut halves) = (0u128, 0u128);
    for f in facts
        .fields
        .iter()
        .filter(|f| f.offset < LOOSE_BYTES as u64)
    {
        let at = 1 << (f.offset / 4);
        if is_half(f) {
            halves |= at;
        } else if f.r#type.kind() == TypeKind::I64 && f.offset.is_multiple_of(4) {
            wholes |= at;
        }
    }
    wholes & (halves | halves >> 1)
}

/// Whether a copy begins or ends in the middle of an eightbyte that is part of
/// an `i128`.
fn pair_cut(facts: &SlotFacts, size: u64) -> bool {
    let cuts = |f: &Field| {
        let mut ends = facts.spans.iter().flat_map(|&(first, end)| [first, end]);
        ends.any(|at| !at.is_multiple_of(8) && f.offset < at && at < f.offset + 16)
    };
    facts.candidate.get()
        && facts.indexed.is_empty()
        && (facts.fields.iter()).any(|f| split_wide(*f, size) && cuts(f))
}

fn words_refused(facts: &SlotFacts, size: u64) -> u128 {
    if !facts.indexed.is_empty() || size > 8 * u64::from(kMaxFields) {
        return u128::MAX;
    }
    let mut refused = 0;
    for f in &facts.fields {
        if !is_half(f) && !is_word(f) {
            refused |= words_between(f.offset, f.offset + storage_bytes(f.r#type));
        }
    }
    for &(first, end) in &facts.spans {
        for at in [first, end] {
            if !at.is_multiple_of(4) {
                refused |= words_between(at, at + 1);
            }
        }
    }
    refused
}

/// Whether one path writes a single half, as the tag of an empty option, and
/// the values that others write to the other half are older than the paths.
/// That half has only one value then, and nothing chooses it.
fn left_open(word: &[HalfStore]) -> bool {
    [false, true].iter().any(|&high| {
        let mut others = word.iter().filter(|store| store.high == high);
        others.next().is_some_and(|store| !store.made_here)
            && others.all(|store| !store.made_here)
            && (word.chunk_by(|x, y| x.block == y.block))
                .any(|block| block.iter().all(|store| store.high != high))
    })
}

/// Gives both sides of a copy what either knows of the words it moves, and
/// tells which of the two slots learned something.
fn agree_on_copy(copy: &SlotCopy, words: &mut [Words]) -> impl Iterator<Item = SlotId> + use<> {
    let (x, y) = (copy.from, copy.to);
    let (at_x, at_y) = (x.offset as u64, y.offset as u64);
    let covered = words_between(at_x, at_x + copy.bytes);
    let there = words_between(at_y, at_y + copy.bytes);
    let (old_x, old_y) = (words[x.slot as usize], words[y.slot as usize]);
    if shifts_words(copy) {
        // All of them are taken apart already.
    } else if at_x % 8 != at_y % 8 {
        // A half that is moved without the other half can be a field of its
        // own on both sides.
        let halves = at_x % 4 == 0 && at_y % 4 == 0;
        let inside = |at: u64, words: u128| match halves {
            true => words_between(at.next_multiple_of(8), (at + copy.bytes) / 8 * 8),
            false => words,
        };
        words[x.slot as usize].refused |= inside(at_x, covered);
        words[y.slot as usize].refused |= inside(at_y, there);
    } else {
        let from_x = old_x.moved(covered, at_x / 8, at_y / 8);
        let from_y = old_y.moved(there, at_y / 8, at_x / 8);
        words[y.slot as usize].learn(from_x);
        words[x.slot as usize].learn(from_y);
    }
    let changed_x = words[x.slot as usize] != old_x;
    let changed_y = words[y.slot as usize] != old_y;
    let learned = [changed_x.then_some(x.slot), changed_y.then_some(y.slot)];
    learned.into_iter().flatten()
}

impl<'a, 'ctx> AggregateSlots<'a, 'ctx> {
    /// Moves the two halves of a word one by one where the word is moved whole
    /// in one place and used as two 32-bit values in others.
    ///
    /// The counter and the end of a range, or the tag and the value of an
    /// option, travel in one register through calls. Kept as one value they
    /// are cut out of it for every use, and put back after every change; as
    /// two they are joined only where the word leaves.
    ///
    /// Gives the words of each slot that are in two halves now, and whether
    /// anything moved a whole one before.
    pub(super) fn part_words(&mut self) -> Result<(Vec<u128>, bool), BadAlloc> {
        let none = (Vec::new(), false);
        let shifted = self.words_shifted()?;
        if shifted.is_empty()
            && !(self.analysis.facts.iter())
                .any(|facts| words_parted(facts) | words_cut(facts) != 0)
        {
            return Ok(none);
        }
        let slots = &self.function.body().slots;
        let mut words = Vec::new();
        vector::reserve(&mut words, slots.len())?;
        for (at, (facts, slot)) in self.analysis.facts.iter().zip(slots).enumerate() {
            // A slot that stays in memory agrees with any way to copy it.
            let word = if facts.stays_whole() {
                Words::default()
            } else {
                let cut = words_cut(facts) | shifted.get(at).copied().unwrap_or(0);
                Words {
                    parted: words_parted(facts) | cut,
                    refused: words_refused(facts, storage_bytes(slot.r#type)),
                    better: cut,
                }
            };
            vector::push(&mut words, word)?;
        }
        self.find_better_words(&mut words)?;
        if words.iter().all(|word| word.better == 0) {
            return Ok(none);
        }
        self.agree_on_words(&mut words)?;
        for word in &mut words {
            word.parted &= word.better & !word.refused;
        }
        if words.iter().all(|word| word.parted == 0) {
            return Ok(none);
        }
        for (facts, word) in self.analysis.facts.iter_mut().zip(&words) {
            if word.parted != 0 {
                distinct(&mut facts.fields);
            }
        }
        let moved = self.move_halves(&words)?;
        let mut halved = Vec::new();
        vector::reserve(&mut halved, words.len())?;
        for word in &words {
            vector::push(&mut halved, word.parted)?;
        }
        Ok((halved, moved))
    }

    /// The words of each slot that a copy moves to where they are none, if
    /// there are any. What a call writes stays whole, and so does what is
    /// copied from there: it is best written where it goes.
    fn words_shifted(&self) -> Result<Vec<u128>, BadAlloc> {
        let mut shifted = Vec::new();
        let (facts, copies) = (&self.analysis.facts, &self.analysis.copies);
        if !copies.iter().any(shifts_words) {
            return Ok(shifted);
        }
        let mut whole = Vec::new();
        vector::reserve(&mut whole, facts.len())?;
        for facts in facts {
            vector::push(&mut whole, facts.stays_whole() || facts.call_written)?;
        }
        for copy in copies.iter() {
            whole[copy.to.slot as usize] |= whole[copy.from.slot as usize];
        }
        for copy in copies.iter().filter(|copy| shifts_words(copy)) {
            let sides = [copy.from, copy.to];
            if sides.iter().any(|side| whole[side.slot as usize]) {
                continue;
            }
            if shifted.is_empty() {
                vector::assign(&mut shifted, facts.len(), 0u128)?;
            }
            for side in sides {
                let first = side.offset as u64;
                shifted[side.slot as usize] |= words_between(first, first + copy.bytes);
            }
        }
        Ok(shifted)
    }

    /// Moves the two eightbytes of an `i128` one by one where a copy begins or
    /// ends in the middle of one of them.
    ///
    /// An object of twelve bytes is passed and returned as one `i128`, and
    /// copied as twelve bytes. The slot can only have a field that ends where
    /// the copy does if nothing covers more than an eightbyte.
    pub(super) fn part_pairs(&mut self) -> Result<bool, BadAlloc> {
        let mut parted = Vec::new();
        let slots = &self.function.body().slots;
        for (at, (facts, slot)) in self.analysis.facts.iter().zip(slots).enumerate() {
            if pair_cut(facts, storage_bytes(slot.r#type)) {
                vector::push(&mut parted, at as SlotId)?;
            }
        }
        if parted.is_empty() {
            return Ok(false);
        }
        self.move_parts(TypeKind::I128, |place| {
            place.offset % 8 == 0 && parted.binary_search(&place.slot).is_ok()
        })
    }

    /// Moves a word as two halves if the slot is used by the halves and nothing
    /// is gained by the whole word: it begins between two eightbytes, so that
    /// it is no register of a call, or only constants are written to it.
    ///
    /// The default of a struct, for one, is written in the widest pieces that
    /// fit, wherever the fields are.
    pub(super) fn part_loose_words(&mut self) -> Result<bool, BadAlloc> {
        if (self.analysis.facts.iter()).all(|facts| words_over_halves(facts) == 0) {
            return Ok(false);
        }
        let mut parted = Vec::new();
        vector::reserve(&mut parted, self.analysis.facts.len())?;
        for facts in &self.analysis.facts {
            vector::push(&mut parted, words_over_halves(facts))?;
        }
        let body = self.function.body();
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while let Some(inst) = body.instructions.get(i as usize) {
                i = inst.next;
                let address = match inst.op {
                    Opcode::Load => inst.ops[0],
                    Opcode::Store if !inst.ops[0].is(ValueKind::Integer) => inst.ops[1],
                    _ => continue,
                };
                if inst.r#type.kind() == TypeKind::I64
                    && let Some(place) = self.place_in_slot(address)
                    && place.offset % 8 == 0
                    && place.offset < LOOSE_BYTES
                {
                    parted[place.slot as usize] &= !(1 << (place.offset / 4));
                }
            }
        }
        if parted.iter().all(|&words| words == 0) {
            return Ok(false);
        }
        self.move_parts(TypeKind::I64, |place| {
            place.offset % 4 == 0
                && place.offset < LOOSE_BYTES
                && parted[place.slot as usize] >> (place.offset / 4) & 1 != 0
        })
    }

    /// Where a load or store reads or writes in a slot.
    fn place_in_slot(&self, address: Value) -> Option<SlotAddress> {
        let mut place = SlotAddress {
            slot: kNoId,
            offset: 0,
        };
        let known = self.analysis.address_of(address, &mut place)
            && self.analysis.address_extent(address) == 0
            && (0..8 * i64::from(kMaxFields)).contains(&place.offset);
        known.then_some(place)
    }

    /// Marks the words that are better taken apart, of those that can be.
    fn find_better_words(&mut self, words: &mut [Words]) -> Result<(), BadAlloc> {
        let mut stores = Vec::new();
        let mut wholes = Vec::new();
        let mut made_in = Vec::new();
        let body = self.function.body();
        vector::assign(&mut made_in, body.temps.len(), kNoId)?;
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while let Some(inst) = body.instructions.get(i as usize) {
                i = inst.next;
                if let Some(made) = made_in.get_mut(inst.result as usize) {
                    *made = block;
                }
                let address = match inst.op {
                    Opcode::Load | Opcode::ZeroInit => inst.ops[0],
                    Opcode::Store => inst.ops[1],
                    _ => continue,
                };
                let Some(place) = self.place_in_slot(address) else {
                    continue;
                };
                let word = place.offset as u32 / 8;
                if words[place.slot as usize].parted >> word & 1 == 0 {
                    continue;
                }
                let bytes = match inst.op {
                    Opcode::ZeroInit => inst.immediate as u64,
                    _ => storage_bytes(inst.r#type),
                };
                if bytes != 4 {
                    vector::push(&mut wholes, (place.slot, word, block))?;
                } else if inst.op != Opcode::Load {
                    let value = inst.ops[0];
                    let made = inst.op == Opcode::Store && value.is(ValueKind::Temp);
                    let store = HalfStore {
                        slot: place.slot,
                        word,
                        block,
                        high: place.offset % 8 != 0,
                        made_here: made && made_in[value.index as usize] == block,
                    };
                    vector::push(&mut stores, store)?;
                }
            }
        }
        stores.sort_unstable_by_key(|store| (store.slot, store.word, store.block, store.high));
        wholes.sort_unstable();
        for word in stores.chunk_by(|x, y| (x.slot, x.word) == (y.slot, y.word)) {
            if left_open(word) {
                words[word[0].slot as usize].better |= 1 << word[0].word;
            }
        }
        self.mark_words_of_loops(&stores, &wholes, words)
    }

    /// A word that a loop changes by halves, and never moves whole, is put
    /// together in every round for nothing.
    fn mark_words_of_loops(
        &mut self,
        stores: &[HalfStore],
        wholes: &[(SlotId, u32, BlockId)],
        words: &mut [Words],
    ) -> Result<(), BadAlloc> {
        if stores.is_empty() {
            return Ok(());
        }
        self.function.ensure_cfg()?;
        let mut forest = LoopForest::default();
        find_loops(
            self.function.body(),
            &self.function.context().cfg,
            &mut forest,
        )?;
        if forest.loops.is_empty() {
            return Ok(());
        }
        // The last word that each loop moves whole.
        let mut moved = Vec::new();
        vector::assign(&mut moved, forest.loops.len(), (kNoId, 0))?;
        for word in stores.chunk_by(|x, y| (x.slot, x.word) == (y.slot, y.word)) {
            let of = (word[0].slot, word[0].word);
            let first = wholes.partition_point(|whole| (whole.0, whole.1) < of);
            let here = wholes[first..].iter();
            for whole in here.take_while(|whole| (whole.0, whole.1) == of) {
                let mut lp = forest.innermost[whole.2 as usize];
                while lp != kNoId && moved[lp as usize] != of {
                    moved[lp as usize] = of;
                    lp = forest.loops[lp as usize].parent;
                }
            }
            let apart = word.iter().any(|store| {
                let lp = forest.innermost[store.block as usize];
                lp != kNoId && moved[lp as usize] != of
            });
            if apart {
                words[of.0 as usize].better |= 1 << of.1;
            }
        }
        Ok(())
    }

    /// The two sides of a copy have to hold the same fields.
    fn agree_on_words(&self, words: &mut [Words]) -> Result<(), BadAlloc> {
        let copies = &self.analysis.copies;
        let kept = |slot: SlotId| self.analysis.facts[slot as usize].stays_whole();
        let mut of_slot = Vec::new();
        let mut work = Vec::new();
        for (at, copy) in copies.iter().enumerate() {
            let (x, y) = (copy.from, copy.to);
            if kept(x.slot) || kept(y.slot) || x.offset < 0 || y.offset < 0 {
                continue;
            }
            vector::push(&mut of_slot, (x.slot, at))?;
            vector::push(&mut of_slot, (y.slot, at))?;
            vector::push(&mut work, at)?;
        }
        of_slot.sort_unstable();
        while let Some(at) = work.pop() {
            for slot in agree_on_copy(&copies[at], words) {
                let first = of_slot.partition_point(|other| other.0 < slot);
                let here = of_slot[first..].iter();
                for &(_, other) in here.take_while(|other| other.0 == slot) {
                    if other != at {
                        vector::push(&mut work, other)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn move_halves(&mut self, words: &[Words]) -> Result<bool, BadAlloc> {
        self.move_parts(TypeKind::I64, |place| {
            place.offset % 8 == 0
                && words[place.slot as usize].parted >> (place.offset / 8) & 1 != 0
        })
    }

    /// Moves every value of type `whole` that is at one of the `parted` places
    /// as two halves.
    fn move_parts(
        &mut self,
        whole: TypeKind,
        parted: impl Fn(&SlotAddress) -> bool,
    ) -> Result<bool, BadAlloc> {
        let mut changed = false;
        for at in 0..self.function.body().layout.len() {
            let block = self.function.body().layout[at];
            let mut prev = kNoId;
            let mut i = self.function.body().blocks[block as usize].first;
            while i != kNoId {
                let inst = self.function.body().instructions[i as usize];
                let zero = whole == TypeKind::I64 && scalar_zero(&inst) && inst.immediate == 8;
                let word = inst.r#type.kind() == whole && inst.flags & IF_VOLATILE.0 == 0;
                let address = match inst.op {
                    Opcode::Load if word => inst.ops[0],
                    Opcode::Store if word => inst.ops[1],
                    Opcode::ZeroInit if zero => inst.ops[0],
                    _ => Value::none(),
                };
                if let Some(place) = self.place_in_slot(address).filter(&parted) {
                    let types = match whole {
                        TypeKind::I128 => [Type::scalar(TypeKind::I64); 2],
                        _ => self.types_of_halves(&place),
                    };
                    if inst.op == Opcode::Load {
                        self.load_halves(block, &mut prev, i, types)?;
                    } else {
                        self.store_halves(block, &mut prev, i, types)?;
                    }
                    changed = true;
                }
                prev = i;
                i = inst.next;
            }
        }
        Ok(changed)
    }

    /// The types that the halves of a word are used at, for a half that
    /// changes its type on the way is a new value.
    fn types_of_halves(&self, word: &SlotAddress) -> [Type; 2] {
        let fields = &self.analysis.facts[word.slot as usize].fields;
        [0, 4].map(|side| {
            let at = word.offset as u64 + side;
            let mut used = fields.iter().filter(|f| f.offset == at && is_half(f));
            used.find(|f| f.r#type.is_integer())
                .map_or(Type::scalar(TypeKind::U32), |f| f.r#type)
        })
    }

    fn then(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        inst: Instruction,
    ) -> Result<Value, BadAlloc> {
        *prev = self.emit(block, *prev, inst, inst.r#type)?;
        Ok(Value::temp(
            self.function.body().instructions[*prev as usize].result,
        ))
    }

    fn load_halves(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        types: [Type; 2],
    ) -> Result<(), BadAlloc> {
        let whole = self.function.body().instructions[id as usize];
        let word = whole.r#type;
        let bytes = storage_bytes(types[0]) as i64;
        let mut halves = [Value::none(); 2];
        for (side, value) in halves.iter_mut().enumerate() {
            let half = types[side];
            let mut load = make_instruction(Opcode::Load, half);
            let address = whole.ops[0];
            load.ops[0] = match side {
                0 => address,
                _ => self.pointer_at(block, prev, address, bytes, whole.location)?,
            };
            load.location = whole.location;
            let loaded = self.then(block, prev, load)?;
            let mut wide = make_instruction(Opcode::Convert, word);
            wide.sub = ConvertOp::ZExt.0;
            wide.ops[0] = loaded;
            set_convert_source_type(&mut wide, half);
            wide.location = whole.location;
            *value = self.then(block, prev, wide)?;
        }
        let mut shift = make_instruction(Opcode::Binary, word);
        shift.sub = BinaryOp::Shl.0;
        shift.ops[0] = halves[1];
        shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(8 * bytes))?;
        shift.location = whole.location;
        let high = self.then(block, prev, shift)?;
        let mut join = make_instruction(Opcode::Binary, word);
        join.sub = BinaryOp::Or.0;
        join.ops[0] = halves[0];
        join.ops[1] = high;
        join.location = whole.location;
        join.result = whole.result;
        // The last of the new instructions stands before this one.
        join.next = self.function.body().instructions[id as usize].next;
        self.function.body_mut().instructions[id as usize] = join;
        Ok(())
    }

    fn store_halves(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        types: [Type; 2],
    ) -> Result<(), BadAlloc> {
        let whole = self.function.body().instructions[id as usize];
        let bytes = storage_bytes(types[0]) as i64;
        let word = match whole.op {
            Opcode::ZeroInit => Type::scalar(TypeKind::I64),
            _ => whole.r#type,
        };
        let value = whole.ops[0];
        let address = whole.ops[usize::from(whole.op == Opcode::Store)];
        let constant = match whole.op {
            Opcode::ZeroInit => Some([0; 2]),
            _ if value.is(ValueKind::Integer) => {
                let Literal { low, high } = self.function.body().literals[value.index as usize];
                Some(match bytes {
                    8 => [low, high],
                    _ => [low & 0xffff_ffff, low >> 32],
                })
            }
            _ => None,
        };
        for (side, &half) in types.iter().enumerate() {
            let mut store = make_instruction(Opcode::Store, half);
            store.location = whole.location;
            store.ops[0] = if let Some(bits) = constant {
                let half = Literal {
                    low: bits[side],
                    high: 0,
                };
                let half = normalize_integer(types[side], half);
                integer_value(self.function.body_mut(), half)?
            } else {
                let mut from = value;
                if side == 1 {
                    let mut shift = make_instruction(Opcode::Binary, word);
                    shift.sub = BinaryOp::UShr.0;
                    shift.ops[0] = value;
                    let count = integer_literal(8 * bytes);
                    shift.ops[1] = integer_value(self.function.body_mut(), count)?;
                    shift.location = whole.location;
                    from = self.then(block, prev, shift)?;
                }
                let mut cut = make_instruction(Opcode::Convert, half);
                cut.sub = ConvertOp::Trunc.0;
                cut.ops[0] = from;
                set_convert_source_type(&mut cut, word);
                cut.location = whole.location;
                self.then(block, prev, cut)?
            };
            if side == 0 {
                store.ops[1] = address;
                *prev = self.emit(block, *prev, store, Type::scalar(TypeKind::Void))?;
            } else {
                store.ops[1] = self.pointer_at(block, prev, address, bytes, whole.location)?;
                store.next = self.function.body().instructions[id as usize].next;
                self.function.body_mut().instructions[id as usize] = store;
            }
        }
        Ok(())
    }
}
