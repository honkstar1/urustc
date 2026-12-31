//! Fields of one integer that are put together again.
//!
//! A packed word is often taken apart and rebuilt from its parts: `x & 0xc00`,
//! `(x >> 5 & 31) << 5` and `x & 31`. Each of them is the word with some of its
//! bits, all at the places where they were, and together they are `x & 0xfff`.
use super::super::lowir_types_h::integer_bits as width;
use super::pieces::most_of;
use super::*;

/// How many operations below one another are looked at.
const DEPTH: u32 = 8;

/// The bits `kept` of `value` moved up by `up` places, or down if that is
/// negative, together with the bits `set`, which are ones.
#[derive(Clone, Copy)]
struct Field {
    value: Value,
    up: i32,
    kept: u64,
    set: u64,
    /// The operations that make it, which nothing else reads.
    made_by: u32,
}

impl Field {
    fn bits(&self) -> u64 {
        self.kept | self.set
    }
    /// Moves it up by `by` places in an integer with the bits `most`.
    fn move_up(&mut self, by: i32, most: u64) {
        self.up += by;
        self.kept = moved(self.kept, by) & most;
        self.set = moved(self.set, by) & most;
    }
}

fn moved(bits: u64, up: i32) -> u64 {
    match up {
        0.. => bits << up,
        _ => bits >> -up,
    }
}

impl Simplifier<'_, '_> {
    /// For (packed >> n) & mask, only mask << n matters in the packed
    /// value. A field inserted above or below those bits need not be built.
    pub(super) fn read_shifted_field(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let root = self.inst(id);
        if BinaryOp(root.sub) != BinaryOp::And
            || !root.ops[1].is(ValueKind::Integer)
            || self.c.level < 2
        {
            return Ok(false);
        }
        let (ty, [old, mask, _]) = (root.r#type, root.ops);
        let Some(shift) = self.checked_producer(old) else {
            return Ok(false);
        };
        if shift.op != Opcode::Binary
            || BinaryOp(shift.sub) != BinaryOp::UShr
            || shift.r#type != ty
            || !shift.ops[1].is(ValueKind::Integer)
        {
            return Ok(false);
        }
        let Some(join) = self.checked_producer(shift.ops[0]) else {
            return Ok(false);
        };
        if join.op != Opcode::Binary
            || BinaryOp(join.sub) != BinaryOp::Or
            || self.is_live_rotate(&join)
        {
            return Ok(false);
        }
        let Some(most) = most_of(ty) else {
            return Ok(false);
        };
        let by = self.body().literals[shift.ops[1].index as usize].low;
        if by == 0 || by >= u64::from(width(ty.kind())) {
            return Ok(false);
        }
        let kept = (self.body().literals[mask.index as usize].low << by) & most;
        let (ir, _, mut facts) = self.pattern_parts();
        let source = projected_or_input(ir, &mut facts, shift.ops[0], ty, kept);
        if source == shift.ops[0] {
            return Ok(false);
        }
        // Other readers of the shift can still need the omitted bits.
        let next = self.binary_before(block, prev, id, BinaryOp::UShr, [source, shift.ops[1]])?;
        self.inst_mut(id).ops[0] = next;
        self.count_reader(old, next);
        Ok(true)
    }

    /// Successive field writes can clear every bit of an old word.
    /// Walk back through (old & clear) | part, checking that no later
    /// clear removes bits of part. Stop before sharing would duplicate work.
    pub(super) fn fully_written_fields(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let root = self.inst(id);
        let (ty, [old, mask, _]) = (root.r#type, root.ops);
        if BinaryOp(root.sub) != BinaryOp::And || !mask.is(ValueKind::Integer) || self.c.level < 2 {
            return Ok(false);
        }
        let Some(most) = most_of(ty) else {
            return Ok(false);
        };
        let mut kept = self.body().literals[mask.index as usize].low & most;
        let mut value = old;
        let mut parts = [Value::none(); DEPTH as usize];
        for i in 0..parts.len() {
            let step = |v: Value, op| {
                self.producer_view(v).filter(|def| {
                    def.op == Opcode::Binary
                        && BinaryOp(def.sub) == op
                        && def.r#type == ty
                        && self.uses.get(def.result as usize) == Some(&1)
                })
            };
            let Some(join) = step(value, BinaryOp::Or) else {
                break;
            };
            let Some((clear, part)) = (0..2).find_map(|k| {
                let clear = step(join.ops[k], BinaryOp::And)?;
                let part = join.ops[1 - k];
                (clear.ops[1].is(ValueKind::Integer)
                    && self.possible_bits(part, ty, 0) & !kept == 0)
                    .then_some((clear, part))
            }) else {
                break;
            };
            parts[i] = part;
            kept &= self.body().literals[clear.ops[1].index as usize].low;
            value = clear.ops[0];
            if kept != 0 {
                continue;
            }
            let mut sum = parts[i];
            for &next in parts[..i].iter().rev() {
                sum = self.binary_before(block, prev, id, BinaryOp::Or, [sum, next])?;
            }
            let inst = self.inst_mut(id);
            inst.op = Opcode::Copy;
            inst.ops = [sum, Value::none(), Value::none()];
            inst.sub = 0;
            inst.flags = 0;
            inst.immediate = 0;
            self.count_reader(old, sum);
            return Ok(true);
        }
        Ok(false)
    }

    /// Joins two fields of a value that the sum or the `or` `id` puts together.
    pub(super) fn join_fields(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let root = self.inst(id);
        let (op, ty) = (BinaryOp(root.sub), root.r#type);
        if !matches!(op, BinaryOp::Or | BinaryOp::Add | BinaryOp::Xor)
            || self.c.level < 2
            || !(self.may_be_field(root.ops[0]) && self.may_be_field(root.ops[1]))
        {
            return Ok(false);
        }
        let parts = [root.ops[0], root.ops[1]];
        let [a, b] = parts.map(|v| self.field_of(v, ty, DEPTH));
        let (Some(most), Some(a), Some(b)) = (most_of(ty), a, b) else {
            return Ok(false);
        };
        let from = self.body().temps[a.value.index as usize].r#type;
        let (bits, source) = (width(ty.kind()), width(from.kind()));
        if a.value != b.value
            || a.up != b.up
            || (op != BinaryOp::Or && a.bits() & b.bits() != 0)
            || (source == bits && from.kind() != ty.kind())
            || (source > bits && a.up < 0)
        {
            return Ok(false);
        }
        let set = a.set | b.set;
        let kept = (a.kept | b.kept) & !set;
        if kept == 0 {
            return Ok(false);
        }
        // What is left of the value where it is moved to.
        let whole = most_of(from).map_or(0, |all| moved(all & most, a.up) & most);
        let steps = [source != bits, a.up != 0, kept != whole, set != 0];
        let steps = steps.iter().filter(|&&step| step).count() as u32;
        if steps > a.made_by + b.made_by {
            return Ok(false);
        }
        let mut value = a.value;
        let mut masked = kept == whole;
        if source < bits && a.up == 0 && !masked {
            let mask = self.integer_of(from, kept)?;
            let mut and = make_instruction(Opcode::Binary, from);
            and.sub = BinaryOp::And.0;
            and.ops = [value, mask, Value::none()];
            value = self.operation_before(block, prev, id, and)?;
            masked = true;
        }
        if source != bits {
            let mut convert = make_instruction(Opcode::Convert, ty);
            convert.sub = match source < bits {
                true => ConvertOp::ZExt.0,
                false => ConvertOp::Trunc.0,
            };
            convert.ops[0] = value;
            set_convert_source_type(&mut convert, from);
            value = self.operation_before(block, prev, id, convert)?;
        }
        let shift = match a.up {
            0.. => BinaryOp::Shl,
            _ => BinaryOp::UShr,
        };
        for (op, by, needed) in [
            (shift, u64::from(a.up.unsigned_abs()), a.up != 0),
            (BinaryOp::And, kept, !masked),
            (BinaryOp::Or, set, set != 0),
        ] {
            if needed {
                let by = self.integer_of(ty, by)?;
                value = self.binary_before(block, prev, id, op, [value, by])?;
            }
        }
        let slot = self.inst_mut(id);
        slot.op = Opcode::Copy;
        slot.sub = 0;
        slot.flags = 0;
        slot.immediate = 0;
        slot.ops = [value, Value::none(), Value::none()];
        self.count_reader(parts[0], value);
        self.count_reader(parts[1], Value::none());
        Ok(true)
    }

    /// Sets several parts of a word at once if the `or` `id` sets the last of
    /// them: `(x & !0xff | 1) & !0xff00 | 0x200` is `x & !0xffff | 0x201`. No bit
    /// of `x` is left when all its parts are set, as of a small array.
    pub(super) fn set_parts_at_once(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let root = self.inst(id);
        let (ty, last, by) = (root.r#type, root.ops[0], root.ops[1]);
        let is_step = |v: Value, op: BinaryOp| {
            (v.is(ValueKind::Temp) && self.uses.get(v.index as usize) == Some(&1))
                .then(|| self.producer_view(v))?
                .filter(|def| def.op == Opcode::Binary && BinaryOp(def.sub) == op)
                .filter(|def| def.ops[1].is(ValueKind::Integer))
        };
        if BinaryOp(root.sub) != BinaryOp::Or
            || !by.is(ValueKind::Integer)
            || self.c.level < 2
            || is_step(last, BinaryOp::And)
                .and_then(|cleared| is_step(cleared.ops[0], BinaryOp::Or))
                .is_none()
        {
            return Ok(false);
        }
        let (Some(most), Some(field)) = (most_of(ty), self.field_of(last, ty, DEPTH)) else {
            return Ok(false);
        };
        let set = field.set | self.body().literals[by.index as usize].low & most;
        let kept = field.kept & !set;
        let from = self.body().temps[field.value.index as usize].r#type;
        let value = if kept == 0 {
            self.integer_of(ty, set)?
        } else if field.up == 0 && from.kind() == ty.kind() && field.made_by > 2 {
            let mask = self.integer_of(ty, kept)?;
            self.binary_before(block, prev, id, BinaryOp::And, [field.value, mask])?
        } else {
            return Ok(false);
        };
        let by = self.integer_of(ty, set)?;
        let slot = self.inst_mut(id);
        slot.ops = [value, by, Value::none()];
        if kept == 0 {
            slot.op = Opcode::Copy;
            slot.sub = 0;
            slot.flags = 0;
            slot.immediate = 0;
            slot.ops[1] = Value::none();
        }
        self.count_reader(last, value);
        Ok(true)
    }

    /// Whether `v` is made as a field is. Most sums are of something else.
    fn may_be_field(&self, v: Value) -> bool {
        v.is(ValueKind::Temp)
            && self.uses.get(v.index as usize) == Some(&1)
            && self.producer_view(v).is_some_and(|def| match def.op {
                Opcode::Binary => def.ops[1].is(ValueKind::Integer),
                Opcode::Convert => ConvertOp(def.sub) == ConvertOp::ZExt,
                _ => false,
            })
    }

    /// `v` as a field of the value furthest down that it can be one of.
    fn field_of(&self, v: Value, ty: Type, depth: u32) -> Option<Field> {
        if !v.is(ValueKind::Temp) {
            return None;
        }
        let most = most_of(ty)?;
        if depth != 0
            && self.uses.get(v.index as usize) == Some(&1)
            && let Some(def) = self.producer_view(v)
            && let Some(field) = self.field_made_by(def, most, depth - 1)
        {
            return Some(field);
        }
        let itself = most_of(self.body().temps[v.index as usize].r#type) == Some(most);
        itself.then_some(Field {
            value: v,
            up: 0,
            kept: most,
            set: 0,
            made_by: 0,
        })
    }

    fn field_made_by(&self, def: &Instruction, most: u64, depth: u32) -> Option<Field> {
        if most_of(def.r#type) != Some(most) {
            return None;
        }
        let sign = |all: u64| all ^ (all >> 1);
        let mut field;
        if def.op == Opcode::Convert {
            let from = convert_source_type(def);
            field = self.field_of(def.ops[0], from, depth)?;
            match ConvertOp(def.sub) {
                ConvertOp::ZExt | ConvertOp::Trunc => {}
                ConvertOp::SExt if field.bits() & sign(most_of(from)?) == 0 => {}
                _ => return None,
            }
            field.kept &= most;
            field.set &= most;
        } else if def.op == Opcode::Binary && def.ops[1].is(ValueKind::Integer) {
            let known = self.body().literals[def.ops[1].index as usize].low & most;
            let places = (known < u64::from(most.count_ones())).then_some(known as i32);
            field = self.field_of(def.ops[0], def.r#type, depth)?;
            match BinaryOp(def.sub) {
                BinaryOp::And => {
                    field.kept &= known;
                    field.set &= known;
                }
                BinaryOp::Or => {
                    field.kept &= !known;
                    field.set |= known;
                }
                BinaryOp::Add | BinaryOp::Xor if known & field.bits() == 0 => field.set |= known,
                BinaryOp::Shl => field.move_up(places?, most),
                BinaryOp::Mul if known.is_power_of_two() => {
                    field.move_up(known.trailing_zeros() as i32, most);
                }
                BinaryOp::UShr => field.move_up(-places?, most),
                BinaryOp::Shr if field.bits() & sign(most) == 0 => field.move_up(-places?, most),
                _ => return None,
            }
        } else {
            return None;
        }
        field.made_by += 1;
        Some(field)
    }
}
