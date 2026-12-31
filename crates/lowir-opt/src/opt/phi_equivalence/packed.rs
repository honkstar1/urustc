use super::*;

const MAX_CANDIDATE_EDGES: u32 = 32;
const MAX_SLICES: usize = 4;
/// The slices of a phi that are cut out of one of its values.
const MAX_CUTS: usize = 2;
const MAX_ROUNDS: usize = 6;
const MAX_JOIN_ROUNDS: usize = 4;

#[inline(always)]
fn packed_word_bits(ty: Type) -> Option<u32> {
    match ty.kind() {
        TypeKind::I16 | TypeKind::U16 => Some(16),
        TypeKind::I32 | TypeKind::U32 => Some(32),
        TypeKind::I64 => Some(64),
        _ => None,
    }
}

#[inline(always)]
fn slice_bits_of(ty: Type) -> Option<u32> {
    match ty.kind() {
        TypeKind::I8 | TypeKind::U8 => Some(8),
        TypeKind::I16 | TypeKind::U16 => Some(16),
        TypeKind::I32 | TypeKind::U32 => Some(32),
        _ => None,
    }
}

#[inline(always)]
fn default_slice_type(bits: u32) -> Type {
    match bits {
        8 => Type::scalar(TypeKind::U8),
        16 => Type::scalar(TypeKind::U16),
        _ => Type::scalar(TypeKind::U32),
    }
}

#[inline(always)]
fn mask_bits_of(mask: u64, width: u32) -> Option<u32> {
    match mask {
        0xff if width > 8 => Some(8),
        0xffff if width > 16 => Some(16),
        0xffff_ffff if width > 32 => Some(32),
        _ => None,
    }
}

pub(super) fn producer_inst(body: &FunctionBody, v: Value) -> Option<&Instruction> {
    if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
        return None;
    }
    let def = body.temps.get(v.index as usize)?.def;
    body.instructions.get(def as usize)
}

fn possible_bits(body: &FunctionBody, v: Value, ty: Type, depth: u32) -> u64 {
    let width = super::super::lowir_types_h::integer_bits(ty.kind());
    if width == 0 || width > 64 {
        return u64::MAX;
    }
    let all = if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    if v.is(ValueKind::Integer) {
        return body
            .literals
            .get(v.index as usize)
            .map_or(all, |l| l.low & all);
    }
    if depth >= 6 {
        return all;
    }
    let Some(def) = producer_inst(body, v) else {
        return all;
    };
    match def.op {
        Opcode::Const => {
            if def.ops[0].is(ValueKind::Integer) {
                body.literals
                    .get(def.ops[0].index as usize)
                    .map_or(all, |l| l.low & all)
            } else {
                all
            }
        }
        Opcode::Copy => {
            if def.ops[0].is(ValueKind::Integer) {
                body.literals
                    .get(def.ops[0].index as usize)
                    .map_or(all, |l| l.low & all)
            } else if def.ops[0].is(ValueKind::Temp)
                && let Some(t) = body.temps.get(def.ops[0].index as usize)
                && t.r#type.is_integer()
                && super::super::lowir_types_h::integer_bits(t.r#type.kind()) == width
            {
                possible_bits(body, def.ops[0], t.r#type, depth + 1) & all
            } else {
                all
            }
        }
        Opcode::Compare => 1,
        Opcode::Unary if UnaryOp(def.sub) == UnaryOp::Not => 1,
        Opcode::Convert if matches!(ConvertOp(def.sub), ConvertOp::ZExt | ConvertOp::Trunc) => {
            let src = convert_source_type(def);
            if src.is_integer() && src.kind() != TypeKind::I128 {
                possible_bits(body, def.ops[0], src, depth + 1) & all
            } else {
                all
            }
        }
        Opcode::Select if def.r#type == ty => {
            (possible_bits(body, def.ops[1], ty, depth + 1)
                | possible_bits(body, def.ops[2], ty, depth + 1))
                & all
        }
        Opcode::Binary if def.r#type == ty => match BinaryOp(def.sub) {
            BinaryOp::Or | BinaryOp::Xor => {
                (possible_bits(body, def.ops[0], ty, depth + 1)
                    | possible_bits(body, def.ops[1], ty, depth + 1))
                    & all
            }
            BinaryOp::And => {
                possible_bits(body, def.ops[0], ty, depth + 1)
                    & possible_bits(body, def.ops[1], ty, depth + 1)
                    & all
            }
            BinaryOp::Shl if def.ops[1].is(ValueKind::Integer) => {
                let s = body
                    .literals
                    .get(def.ops[1].index as usize)
                    .map_or(u64::MAX, |l| l.low);
                if s >= u64::from(width) {
                    0
                } else {
                    (possible_bits(body, def.ops[0], ty, depth + 1) << s) & all
                }
            }
            BinaryOp::UShr if def.ops[1].is(ValueKind::Integer) => {
                let s = body
                    .literals
                    .get(def.ops[1].index as usize)
                    .map_or(u64::MAX, |l| l.low);
                if s >= u64::from(width) {
                    0
                } else {
                    (possible_bits(body, def.ops[0], ty, depth + 1) >> s) & all
                }
            }
            _ => all,
        },
        _ => all,
    }
}

#[derive(Clone, Copy)]
enum SliceVal {
    Lit(u64),
    Temp(Value, Type),
    /// The slice that starts at this bit of another candidate, or the same one.
    Part(u32, u32),
    /// A slice of a value that shows nothing of its parts, like the result of a
    /// call. It is cut out where the path comes from.
    Cut(Value),
}

/// The candidate that each temporary is the result of.
#[derive(Clone, Copy)]
struct SliceQuery<'a> {
    cand_of: &'a [u32],
    bits: u32,
}

fn extract_slice(
    body: &FunctionBody,
    q: SliceQuery<'_>,
    v: Value,
    ty: Type,
    start: u32,
    depth: u32,
) -> Option<SliceVal> {
    let bits = q.bits;
    let width = super::super::lowir_types_h::integer_bits(ty.kind());
    if width == 0 || width > 64 || start + bits > width {
        return None;
    }
    let slice_mask = (1u64 << bits) - 1;
    if v.is(ValueKind::Integer) {
        let lit = body.literals.get(v.index as usize)?;
        return Some(SliceVal::Lit((lit.low >> start) & slice_mask));
    }
    if !v.is(ValueKind::Temp) {
        return None;
    }
    let cand = q.cand_of[v.index as usize];
    if cand != kNoId && bits < width {
        return Some(SliceVal::Part(cand, start));
    }
    if start == 0 && width == bits {
        let mut cur = v;
        let mut cur_ty = body.temps.get(cur.index as usize)?.r#type;
        if !cur_ty.is_integer() || super::super::lowir_types_h::integer_bits(cur_ty.kind()) != bits
        {
            return None;
        }
        for _ in 0..4 {
            let Some(def) = producer_inst(body, cur) else {
                break;
            };
            if def.op == Opcode::Const && def.ops[0].is(ValueKind::Integer) {
                let lit = body.literals.get(def.ops[0].index as usize)?;
                return Some(SliceVal::Lit(lit.low & slice_mask));
            }
            if def.op == Opcode::Copy && def.flags == 0 {
                if def.ops[0].is(ValueKind::Integer) {
                    let lit = body.literals.get(def.ops[0].index as usize)?;
                    return Some(SliceVal::Lit(lit.low & slice_mask));
                }
                if def.ops[0].is(ValueKind::Temp)
                    && let Some(t) = body.temps.get(def.ops[0].index as usize)
                    && t.r#type.is_integer()
                    && super::super::lowir_types_h::integer_bits(t.r#type.kind()) == bits
                {
                    cur = def.ops[0];
                    cur_ty = t.r#type;
                    continue;
                }
            }
            break;
        }
        return Some(SliceVal::Temp(cur, cur_ty));
    }
    if depth >= 8 {
        return None;
    }
    let def = producer_inst(body, v)?;
    match def.op {
        Opcode::Const if def.ops[0].is(ValueKind::Integer) => {
            let lit = body.literals.get(def.ops[0].index as usize)?;
            Some(SliceVal::Lit((lit.low >> start) & slice_mask))
        }
        Opcode::Copy if def.flags == 0 => {
            if def.ops[0].is(ValueKind::Integer) {
                let lit = body.literals.get(def.ops[0].index as usize)?;
                return Some(SliceVal::Lit((lit.low >> start) & slice_mask));
            }
            if def.ops[0].is(ValueKind::Temp)
                && let Some(t) = body.temps.get(def.ops[0].index as usize)
                && t.r#type.is_integer()
                && super::super::lowir_types_h::integer_bits(t.r#type.kind()) == width
            {
                extract_slice(body, q, def.ops[0], t.r#type, start, depth + 1)
            } else {
                None
            }
        }
        Opcode::Convert if ConvertOp(def.sub) == ConvertOp::ZExt => {
            let src_ty = convert_source_type(def);
            if !src_ty.is_integer() || src_ty.kind() == TypeKind::I128 {
                return None;
            }
            let src_bits = super::super::lowir_types_h::integer_bits(src_ty.kind());
            if start >= src_bits {
                Some(SliceVal::Lit(0))
            } else if start + bits <= src_bits {
                extract_slice(body, q, def.ops[0], src_ty, start, depth + 1)
            } else {
                None
            }
        }
        Opcode::Convert if ConvertOp(def.sub) == ConvertOp::Trunc => {
            let src_ty = convert_source_type(def);
            if !src_ty.is_integer() || src_ty.kind() == TypeKind::I128 {
                return None;
            }
            extract_slice(body, q, def.ops[0], src_ty, start, depth + 1)
        }
        Opcode::Binary if def.r#type == ty => match BinaryOp(def.sub) {
            BinaryOp::Or => {
                let mask = slice_mask << start;
                if possible_bits(body, def.ops[1], ty, 0) & mask == 0 {
                    extract_slice(body, q, def.ops[0], ty, start, depth + 1)
                } else if possible_bits(body, def.ops[0], ty, 0) & mask == 0 {
                    extract_slice(body, q, def.ops[1], ty, start, depth + 1)
                } else {
                    None
                }
            }
            BinaryOp::Shl if def.ops[1].is(ValueKind::Integer) => {
                let s = body.literals.get(def.ops[1].index as usize)?.low;
                if s >= u64::from(start + bits) {
                    Some(SliceVal::Lit(0))
                } else if s <= u64::from(start) {
                    extract_slice(body, q, def.ops[0], ty, start - s as u32, depth + 1)
                } else {
                    None
                }
            }
            BinaryOp::UShr if def.ops[1].is(ValueKind::Integer) => {
                let s = body.literals.get(def.ops[1].index as usize)?.low;
                if s >= u64::from(width) || u64::from(start) + s >= u64::from(width) {
                    Some(SliceVal::Lit(0))
                } else if u64::from(start + bits) + s <= u64::from(width) {
                    extract_slice(body, q, def.ops[0], ty, start + s as u32, depth + 1)
                } else {
                    None
                }
            }
            BinaryOp::And if def.ops[1].is(ValueKind::Integer) => {
                let m = body.literals.get(def.ops[1].index as usize)?.low;
                let mask = slice_mask << start;
                if (m & mask) == 0 {
                    Some(SliceVal::Lit(0))
                } else if (m & mask) == mask {
                    extract_slice(body, q, def.ops[0], ty, start, depth + 1)
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum UseKind {
    Trunc(Type),
    ZExt,
}

#[derive(Clone, Copy)]
struct UseRecord {
    id: InstId,
    kind: UseKind,
    bits: u32,
}

#[derive(Clone, Copy)]
struct Rewrite {
    id: InstId,
    kind: UseKind,
    slice_idx: usize,
}

/// Some bits of a candidate, which get a phi of their own.
struct Slice {
    start: u32,
    bits: u32,
    preferred: Type,
    ty: Type,
    arms: Vec<SliceVal>,
    constant: Option<u64>,
    temp: TempId,
}

struct Candidate {
    phi_id: InstId,
    block: BlockId,
    result: TempId,
    ty: Type,
    width: u32,
    disqualified: bool,
    direct_uses: Vec<UseRecord>,
    slices: Vec<Slice>,
    rewrites: Vec<Rewrite>,
    /// The candidates that stay whole if this one does.
    dependents: Vec<u32>,
    /// The path whose value the slices have to be cut out of.
    cut: Option<usize>,
}

/// `at` stays whole, and so does each candidate that needs its parts or that
/// it reads as a whole.
fn disqualify(cands: &mut [Candidate], at: usize) -> Result<(), BadAlloc> {
    let mut pending = Vec::new();
    vector::push(&mut pending, at as u32)?;
    while let Some(at) = pending.pop() {
        let cand = &mut cands[at as usize];
        if std::mem::replace(&mut cand.disqualified, true) {
            continue;
        }
        vector::insert_copy(&mut pending, &cand.dependents)?;
    }
    Ok(())
}

struct ShiftUse {
    id: InstId,
    result: TempId,
    shift: u32,
    cand_idx: usize,
    non_narrow: bool,
    consumers: Vec<UseRecord>,
}

// A join of literals alone is packed too: a result returned in a word is a
// literal on every path of the callee, and the caller reads one field of it.
fn has_packed_incoming(body: &FunctionBody, phi: &Instruction, width: u32) -> bool {
    let first = phi.extra_first as usize;
    let count = (phi.extra_count & !1) as usize;
    let Some(row) = body.operands.get(first..first + count) else {
        return false;
    };
    let mut saw_packed = false;
    let mut literals = true;
    for pair in row.as_chunks::<2>().0 {
        let v = pair[1];
        if v.is(ValueKind::Integer) {
            continue;
        }
        literals = false;
        if !v.is(ValueKind::Temp) {
            return false;
        }
        if v.index == phi.result {
            continue;
        }
        if let Some(def) = producer_inst(body, v) {
            let packed = match def.op {
                Opcode::Binary if def.r#type == phi.r#type => {
                    BinaryOp(def.sub) == BinaryOp::Or
                        || (BinaryOp(def.sub) == BinaryOp::Shl && def.ops[1].is(ValueKind::Integer))
                }
                Opcode::Convert if ConvertOp(def.sub) == ConvertOp::ZExt => {
                    let src = convert_source_type(def);
                    src.is_integer()
                        && src.kind() != TypeKind::I128
                        && super::super::lowir_types_h::integer_bits(src.kind()) < width
                }
                _ => false,
            };
            saw_packed = saw_packed || packed;
        }
    }
    saw_packed || literals
}

// An instruction that can read a part of its first operand.
fn narrows(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Convert => ConvertOp(inst.sub) == ConvertOp::Trunc,
        Opcode::Binary => matches!(BinaryOp(inst.sub), BinaryOp::And | BinaryOp::UShr),
        _ => false,
    }
}

/// A part of a phi that an `and` keeps, for the next value of a candidate.
struct Kept {
    part: TempId,
    /// Joins the part with a new one.
    join: TempId,
    reader: u32,
}

fn kept_parts(body: &FunctionBody, cands: &[Candidate]) -> Result<Vec<Kept>, BadAlloc> {
    let mut kept = Vec::new();
    for (reader, cand) in cands.iter().enumerate() {
        for v in arms(body, &body.instructions[cand.phi_id as usize]) {
            let Some(join) = producer_inst(body, v)
                .filter(|join| join.op == Opcode::Binary && BinaryOp(join.sub) == BinaryOp::Or)
            else {
                continue;
            };
            for part in &join.ops[..2] {
                if producer_inst(body, *part).is_some_and(|def| {
                    def.op == Opcode::Binary && BinaryOp(def.sub) == BinaryOp::And
                }) {
                    vector::push(
                        &mut kept,
                        Kept {
                            part: part.index,
                            join: join.result,
                            reader: reader as u32,
                        },
                    )?;
                }
            }
        }
    }
    kept.sort_unstable_by_key(|kept| kept.part);
    Ok(kept)
}

/// The places in `kept` of the part `part`, if only the next values of
/// candidates read it. The parts of those then replace the `and` and the join.
fn only_kept(kept: &[Kept], uses: &[u32], part: TempId) -> std::ops::Range<usize> {
    let first = kept.partition_point(|kept| kept.part < part);
    let count = kept[first..].partition_point(|kept| kept.part == part);
    let once = uses[part as usize] == 1
        && kept[first..]
            .first()
            .is_some_and(|kept| uses[kept.join as usize] == count as u32);
    first..first + if once { count } else { 0 }
}

// Does an instruction read a part of any of these phis? In few bodies one does,
// so ask that before looking at any other use.
fn any_narrowed(body: &FunctionBody, cand_of: &[u32]) -> bool {
    body.layout.iter().any(|&b| {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if narrows(inst)
                && inst.ops[0].is(ValueKind::Temp)
                && cand_of[inst.ops[0].index as usize] != kNoId
            {
                return true;
            }
            i = inst.next;
        }
        false
    })
}

fn classify_packed_uses(
    body: &FunctionBody,
    cands: &mut [Candidate],
    cand_of: &[u32],
    shifts: &mut Vec<ShiftUse>,
) -> Result<bool, BadAlloc> {
    if !any_narrowed(body, cand_of) {
        return Ok(false);
    }
    // Both are made when the first `and` asks.
    let mut uses = Vec::new();
    let mut kept = Vec::new();
    // Candidates no use has ruled out yet.
    let mut open = cands.len();
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let mut classify = |v: Value| -> Result<(), BadAlloc> {
                if !v.is(ValueKind::Temp) {
                    return Ok(());
                }
                let ci = cand_of[v.index as usize];
                if ci == kNoId {
                    return Ok(());
                }
                let ci = ci as usize;
                if i == cands[ci].phi_id || cands[ci].disqualified {
                    return Ok(());
                }
                let width = cands[ci].width;
                let phi_ty = cands[ci].ty;
                if inst.op == Opcode::Convert
                    && ConvertOp(inst.sub) == ConvertOp::Trunc
                    && inst.ops[0] == v
                    && let Some(bits) = slice_bits_of(inst.r#type)
                    && bits < width
                {
                    vector::push(
                        &mut cands[ci].direct_uses,
                        UseRecord {
                            id: i,
                            kind: UseKind::Trunc(inst.r#type),
                            bits,
                        },
                    )?;
                } else if inst.op == Opcode::Binary
                    && BinaryOp(inst.sub) == BinaryOp::And
                    && inst.r#type == phi_ty
                    && inst.ops[0] == v
                    && inst.ops[1].is(ValueKind::Integer)
                    && let Some(lit) = body.literals.get(inst.ops[1].index as usize)
                    && let Some(bits) = mask_bits_of(lit.low, width)
                {
                    vector::push(
                        &mut cands[ci].direct_uses,
                        UseRecord {
                            id: i,
                            kind: UseKind::ZExt,
                            bits,
                        },
                    )?;
                } else if inst.op == Opcode::Binary
                    && BinaryOp(inst.sub) == BinaryOp::And
                    && inst.ops[1].is(ValueKind::Integer)
                    && let readers = {
                        if uses.is_empty() {
                            count_uses(body, &mut uses)?;
                            kept = kept_parts(body, cands)?;
                        }
                        only_kept(&kept, &uses, inst.result)
                    }
                    && !readers.is_empty()
                {
                    // Nothing is left that reads it, unless a reader stays whole.
                    for kept in &kept[readers] {
                        vector::push(&mut cands[kept.reader as usize].dependents, ci as u32)?;
                    }
                } else if inst.op == Opcode::Phi && cand_of[inst.result as usize] != kNoId {
                    let reader = cand_of[inst.result as usize] as usize;
                    vector::push(&mut cands[reader].dependents, ci as u32)?;
                } else if inst.op == Opcode::Binary
                    && BinaryOp(inst.sub) == BinaryOp::UShr
                    && inst.r#type == phi_ty
                    && inst.ops[0] == v
                    && inst.ops[1].is(ValueKind::Integer)
                    && inst.result != kNoId
                    && let Some(lit) = body.literals.get(inst.ops[1].index as usize)
                    && lit.low > 0
                    && lit.low < u64::from(width)
                {
                    vector::push(
                        shifts,
                        ShiftUse {
                            id: i,
                            result: inst.result,
                            shift: lit.low as u32,
                            cand_idx: ci,
                            non_narrow: false,
                            consumers: Vec::new(),
                        },
                    )?;
                } else {
                    // A candidate that reads this one after it was ruled out
                    // itself rules it out below.
                    cands[ci].disqualified = true;
                    open -= 1;
                }
                Ok(())
            };
            for v in inst.ops {
                classify(v)?;
            }
            if inst.extra_count != 0 {
                let first = inst.extra_first as usize;
                let end = first + inst.extra_count as usize;
                if inst.op == Opcode::Phi {
                    let mut k = first + 1;
                    while k < end {
                        classify(body.operands[k])?;
                        k += 2;
                    }
                } else if matches!(inst.op, Opcode::Call | Opcode::Asm) {
                    for &operand in body.operands.iter().take(end).skip(first) {
                        classify(operand)?;
                    }
                }
            }
            if open == 0 {
                // Nothing is left to split, whatever the rest reads.
                return Ok(false);
            }
            i = inst.next;
        }
    }

    for at in 0..cands.len() {
        // Again, now that it is known which candidates each one reads.
        if std::mem::take(&mut cands[at].disqualified) {
            disqualify(cands, at)?;
        }
    }

    if !shifts.is_empty() {
        let mut shift_of = Vec::new();
        vector::assign(&mut shift_of, body.temps.len(), kNoId)?;
        let mut active_shifts = false;
        for (si, sh) in shifts.iter().enumerate() {
            if !cands[sh.cand_idx].disqualified {
                shift_of[sh.result as usize] = si as u32;
                active_shifts = true;
            }
        }
        if active_shifts {
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    let mut check_consumer = |v: Value| -> Result<(), BadAlloc> {
                        if !v.is(ValueKind::Temp) {
                            return Ok(());
                        }
                        let si = shift_of[v.index as usize];
                        if si == kNoId {
                            return Ok(());
                        }
                        let si = si as usize;
                        let ci = shifts[si].cand_idx;
                        if cands[ci].disqualified || shifts[si].non_narrow {
                            return Ok(());
                        }
                        let width = cands[ci].width;
                        let phi_ty = cands[ci].ty;
                        let shift = shifts[si].shift;
                        if inst.op == Opcode::Convert
                            && ConvertOp(inst.sub) == ConvertOp::Trunc
                            && inst.ops[0] == v
                            && let Some(bits) = slice_bits_of(inst.r#type)
                            && shift + bits <= width
                        {
                            vector::push(
                                &mut shifts[si].consumers,
                                UseRecord {
                                    id: i,
                                    kind: UseKind::Trunc(inst.r#type),
                                    bits,
                                },
                            )?;
                        } else if inst.op == Opcode::Binary
                            && BinaryOp(inst.sub) == BinaryOp::And
                            && inst.r#type == phi_ty
                            && inst.ops[0] == v
                            && inst.ops[1].is(ValueKind::Integer)
                            && let Some(lit) = body.literals.get(inst.ops[1].index as usize)
                            && let Some(bits) = mask_bits_of(lit.low, width)
                            && shift + bits <= width
                        {
                            vector::push(
                                &mut shifts[si].consumers,
                                UseRecord {
                                    id: i,
                                    kind: UseKind::ZExt,
                                    bits,
                                },
                            )?;
                        } else {
                            shifts[si].non_narrow = true;
                        }
                        Ok(())
                    };
                    for v in inst.ops {
                        check_consumer(v)?;
                    }
                    if inst.extra_count != 0 {
                        let first = inst.extra_first as usize;
                        let end = first + inst.extra_count as usize;
                        if inst.op == Opcode::Phi {
                            let mut k = first + 1;
                            while k < end {
                                check_consumer(body.operands[k])?;
                                k += 2;
                            }
                        } else if matches!(inst.op, Opcode::Call | Opcode::Asm) {
                            for &operand in body.operands.iter().take(end).skip(first) {
                                check_consumer(operand)?;
                            }
                        }
                    }
                    i = inst.next;
                }
            }
        }
    }

    Ok(true)
}
fn packed_candidates(
    body: &FunctionBody,
    cand_of: &mut Vec<u32>,
) -> Result<Vec<Candidate>, BadAlloc> {
    let mut cands: Vec<Candidate> = Vec::new();
    // Phis that may join candidates.
    let mut joins: Vec<(BlockId, InstId)> = Vec::new();
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if inst.op != Opcode::Phi {
                break;
            }
            if inst.result != kNoId
                && inst.extra_count >= 4
                && inst.extra_count <= MAX_CANDIDATE_EDGES
                && let Some(width) = packed_word_bits(inst.r#type)
            {
                if has_packed_incoming(body, inst, width) {
                    vector::push(&mut cands, Candidate::new(b, i, inst, width))?;
                } else if arms(body, inst)
                    .any(|v| producer_inst(body, v).is_some_and(|def| def.op == Opcode::Phi))
                {
                    vector::push(&mut joins, (b, i))?;
                }
            }
            i = inst.next;
        }
    }
    if cands.is_empty() {
        return Ok(cands);
    }
    vector::assign(cand_of, body.temps.len(), kNoId)?;
    for (ci, cand) in cands.iter().enumerate() {
        cand_of[cand.result as usize] = ci as u32;
    }
    for _ in 0..MAX_JOIN_ROUNDS {
        let before = cands.len();
        for &(b, i) in &joins {
            let inst = &body.instructions[i as usize];
            if cand_of[inst.result as usize] == kNoId
                && arms(body, inst)
                    .any(|v| v.is(ValueKind::Temp) && cand_of[v.index as usize] != kNoId)
                && let Some(width) = packed_word_bits(inst.r#type)
            {
                cand_of[inst.result as usize] = cands.len() as u32;
                vector::push(&mut cands, Candidate::new(b, i, inst, width))?;
            }
        }
        if cands.len() == before {
            break;
        }
    }
    Ok(cands)
}

impl Candidate {
    fn new(block: BlockId, phi_id: InstId, phi: &Instruction, width: u32) -> Self {
        Self {
            phi_id,
            block,
            result: phi.result,
            ty: phi.r#type,
            width,
            disqualified: false,
            direct_uses: Vec::new(),
            slices: Vec::new(),
            rewrites: Vec::new(),
            dependents: Vec::new(),
            cut: None,
        }
    }

    /// The place of a slice in `slices`, which it joins if it is new.
    fn slice(&mut self, start: u32, bits: u32, kind: UseKind) -> Result<Option<usize>, BadAlloc> {
        let preferred = match kind {
            UseKind::Trunc(ty) => ty,
            UseKind::ZExt => Type::scalar(TypeKind::Void),
        };
        for (at, slice) in self.slices.iter_mut().enumerate() {
            if slice.start == start && slice.bits == bits {
                if slice.preferred.is_void() {
                    slice.preferred = preferred;
                }
                return Ok(Some(at));
            }
        }
        if self.slices.len() == MAX_SLICES {
            return Ok(None);
        }
        vector::push(
            &mut self.slices,
            Slice {
                start,
                bits,
                preferred,
                ty: Type::scalar(TypeKind::Void),
                arms: Vec::new(),
                constant: None,
                temp: kNoId,
            },
        )?;
        Ok(Some(self.slices.len() - 1))
    }

    fn place(&self, start: u32, bits: u32) -> Option<usize> {
        self.slices
            .iter()
            .position(|slice| slice.start == start && slice.bits == bits)
    }

    /// Notes the instruction that reads a slice.
    fn rewrite(
        &mut self,
        id: InstId,
        start: u32,
        bits: u32,
        kind: UseKind,
    ) -> Result<bool, BadAlloc> {
        let Some(slice_idx) = self.slice(start, bits, kind)? else {
            return Ok(false);
        };
        vector::push(
            &mut self.rewrites,
            Rewrite {
                id,
                kind,
                slice_idx,
            },
        )?;
        Ok(true)
    }
}

/// The values that a phi takes.
pub(super) fn arms<'a>(
    body: &'a FunctionBody,
    phi: &Instruction,
) -> impl Iterator<Item = Value> + 'a {
    let first = phi.extra_first as usize;
    let row = &body.operands[first..first + (phi.extra_count & !1) as usize];
    row.as_chunks::<2>().0.iter().map(|pair| pair[1])
}

/// The slices that the uses of each candidate read.
fn read_slices(cands: &mut [Candidate], shifts: &[ShiftUse]) -> Result<(), BadAlloc> {
    for at in 0..cands.len() {
        let cand = &mut cands[at];
        let mut fits = true;
        for u in std::mem::take(&mut cand.direct_uses) {
            fits = fits && cand.rewrite(u.id, 0, u.bits, u.kind)?;
        }
        if !fits {
            disqualify(cands, at)?;
        }
    }
    for shift in shifts {
        let cand = &mut cands[shift.cand_idx];
        let mut fits = true;
        if shift.non_narrow {
            let rest = cand.width - shift.shift;
            fits = matches!(rest, 8 | 16 | 32)
                && cand.rewrite(shift.id, shift.shift, rest, UseKind::ZExt)?;
        } else {
            for u in &shift.consumers {
                fits = fits && cand.rewrite(u.id, shift.shift, u.bits, u.kind)?;
            }
        }
        if !fits {
            disqualify(cands, shift.cand_idx)?;
        }
    }
    Ok(())
}

/// Finds each slice in every value that its phi takes. A slice of another
/// candidate becomes a slice to find as well.
fn find_arms(
    body: &FunctionBody,
    cands: &mut [Candidate],
    cand_of: &[u32],
) -> Result<(), BadAlloc> {
    let mut pending = Vec::new();
    for (ci, cand) in cands.iter().enumerate() {
        for at in 0..cand.slices.len() {
            vector::push(&mut pending, (ci, at))?;
        }
    }
    while let Some((ci, at)) = pending.pop() {
        if cands[ci].disqualified {
            continue;
        }
        let (start, bits, ty) = {
            let slice = &cands[ci].slices[at];
            (slice.start, slice.bits, cands[ci].ty)
        };
        let phi = &body.instructions[cands[ci].phi_id as usize];
        let query = SliceQuery { cand_of, bits };
        let mut found = Vec::new();
        for (path, v) in arms(body, phi).enumerate() {
            let mut value = extract_slice(body, query, v, ty, start, 0);
            if value.is_none()
                && cands[ci].cut.is_none_or(|cut| cut == path)
                && cands[ci].slices.len() <= MAX_CUTS
                && can_cut(body, &cands[ci], path, v)
            {
                cands[ci].cut = Some(path);
                value = Some(SliceVal::Cut(v));
            }
            let Some(value) = value else {
                disqualify(cands, ci)?;
                break;
            };
            if let SliceVal::Part(other, start) = value {
                let from = &mut cands[other as usize];
                let known = from.slices.len();
                let place = if from.disqualified {
                    None
                } else {
                    from.slice(start, bits, UseKind::ZExt)?
                };
                let Some(place) = place else {
                    disqualify(cands, ci)?;
                    break;
                };
                vector::push(&mut from.dependents, ci as u32)?;
                if place == known {
                    vector::push(&mut pending, (other as usize, place))?;
                }
            }
            vector::push(&mut found, value)?;
        }
        cands[ci].slices[at].arms = found;
    }
    for ci in 0..cands.len() {
        // Another candidate can have asked for more slices since.
        if cands[ci].cut.is_some() && cands[ci].slices.len() > MAX_CUTS {
            disqualify(cands, ci)?;
        }
    }
    Ok(())
}

/// Whether slices of `v` can be made at the end of the block that `path` of the
/// phi comes from. A handler is entered from within a block, not from its end.
fn can_cut(body: &FunctionBody, cand: &Candidate, path: usize, v: Value) -> bool {
    let phi = &body.instructions[cand.phi_id as usize];
    let from = body.operands[phi.extra_first as usize + 2 * path].index;
    let last = body.blocks[from as usize].last;
    let Some(end) = body.instructions.get(last as usize) else {
        return false;
    };
    let targets = match end.op {
        Opcode::Jump => &end.ops[..1],
        Opcode::Branch => &end.ops[1..],
        _ => return false,
    };
    targets.iter().any(|to| to.index == cand.block)
        && v.is(ValueKind::Temp)
        && body.temps[v.index as usize].r#type == cand.ty
}

/// Reads the slice at the end of the block `from`.
fn cut_out(
    body: &mut FunctionBody,
    from: BlockId,
    v: Value,
    slice: &Slice,
) -> Result<Value, BadAlloc> {
    let ty = body.temps[v.index as usize].r#type;
    let mut part = v;
    let add = |body: &mut FunctionBody, mut inst: Instruction| {
        let last = body.blocks[from as usize].last;
        inst.location = body.instructions[last as usize].location;
        let result_type = inst.r#type;
        let id = append_instruction(body, inst)?;
        let result = append_temp(body, result_type, id)?;
        body.instructions[id as usize].result = result;
        let after = previous_in_block(body, from, last);
        insert_after(body, from, after, id);
        Ok(Value::temp(result))
    };
    if slice.start != 0 {
        let mut shift = make_instruction(Opcode::Binary, ty);
        shift.sub = BinaryOp::UShr.0;
        shift.ops[0] = part;
        let by = Literal {
            low: u64::from(slice.start),
            high: 0,
        };
        shift.ops[1] = integer_value(body, by)?;
        part = add(body, shift)?;
    }
    let mut narrow = make_instruction(Opcode::Convert, slice.ty);
    narrow.sub = ConvertOp::Trunc.0;
    set_convert_source_type(&mut narrow, ty);
    narrow.ops[0] = part;
    add(body, narrow)
}

/// Gives each slice the type of the values that its phi takes. Slices that are
/// joined need the same one.
fn type_slices(cands: &mut [Candidate]) -> Result<(), BadAlloc> {
    // The slices of all candidates in a row, each with the next of its group.
    let mut first = Vec::new();
    let mut group = Vec::new();
    for cand in cands.iter() {
        vector::push(&mut first, group.len())?;
        for _ in &cand.slices {
            let at = group.len();
            vector::push(&mut group, at)?;
        }
    }
    let find = |group: &mut [usize], mut at: usize| {
        while group[at] != at {
            group[at] = group[group[at]];
            at = group[at];
        }
        at
    };
    let mut joined = Vec::new();
    vector::assign(&mut joined, group.len(), false)?;
    for (ci, cand) in cands.iter().enumerate() {
        for (at, slice) in cand.slices.iter().enumerate() {
            for arm in &slice.arms {
                if let SliceVal::Part(other, start) = *arm
                    && let Some(place) = cands[other as usize].place(start, slice.bits)
                {
                    let one = find(&mut group, first[ci] + at);
                    let two = find(&mut group, first[other as usize] + place);
                    if one != two {
                        group[one] = two;
                        joined[one] = true;
                        joined[two] = true;
                    }
                }
            }
        }
    }
    let void = Type::scalar(TypeKind::Void);
    let mut types = Vec::new();
    vector::assign(&mut types, group.len(), void)?;
    for ci in 0..cands.len() {
        let mut same = true;
        for (at, slice) in cands[ci].slices.iter().enumerate() {
            let ty = &mut types[find(&mut group, first[ci] + at)];
            for arm in &slice.arms {
                if let SliceVal::Temp(_, t) = *arm {
                    same = same && (ty.is_void() || *ty == t);
                    *ty = t;
                }
            }
        }
        if !same {
            disqualify(cands, ci)?;
        }
    }
    for (ci, cand) in cands.iter_mut().enumerate() {
        for (at, slice) in cand.slices.iter_mut().enumerate() {
            let root = find(&mut group, first[ci] + at);
            slice.ty = if !types[root].is_void() {
                types[root]
            } else if joined[root] || slice.preferred.is_void() {
                default_slice_type(slice.bits)
            } else {
                slice.preferred
            };
            slice.constant = slice.only_literal(ci as u32);
        }
    }
    Ok(())
}

impl Slice {
    /// The literal that every arm is, apart from the slice `ci` itself.
    fn only_literal(&self, ci: u32) -> Option<u64> {
        let mut only = None;
        for arm in &self.arms {
            match *arm {
                SliceVal::Lit(c) if only.is_none_or(|k| k == c) => only = Some(c),
                SliceVal::Part(other, start) if (other, start) == (ci, self.start) => {}
                _ => return None,
            }
        }
        only
    }
}

/// Makes a phi for each slice, and lets the uses of the candidates read them.
fn rewrite_packed_phis(body: &mut FunctionBody, cands: &mut [Candidate]) -> Result<bool, BadAlloc> {
    let split = |cand: &Candidate| !cand.disqualified && !cand.slices.is_empty();
    // Slices take each other's values, so name all of them first.
    for cand in cands.iter_mut().filter(|cand| split(cand)) {
        let location = body.instructions[cand.phi_id as usize].location;
        for slice in cand
            .slices
            .iter_mut()
            .filter(|slice| slice.constant.is_none())
        {
            let mut phi = make_instruction(Opcode::Phi, slice.ty);
            phi.location = location;
            let id = append_instruction(body, phi)?;
            slice.temp = append_temp(body, slice.ty, id)?;
            body.instructions[id as usize].result = slice.temp;
            insert_after(body, cand.block, kNoId, id);
        }
    }
    let mut changed = false;
    let mut pairs: Vec<Value> = Vec::new();
    for cand in cands.iter().filter(|cand| split(cand)) {
        let phi = body.instructions[cand.phi_id as usize];
        for slice in cand.slices.iter().filter(|slice| slice.constant.is_none()) {
            pairs.clear();
            for (e, arm) in slice.arms.iter().enumerate() {
                let value = match *arm {
                    SliceVal::Lit(c) => literal_slice(body, slice.ty, c)?,
                    SliceVal::Temp(v, _) => v,
                    SliceVal::Cut(v) => {
                        let from = body.operands[phi.extra_first as usize + 2 * e].index;
                        cut_out(body, from, v, slice)?
                    }
                    SliceVal::Part(other, start) => {
                        let from = &cands[other as usize];
                        let from = &from.slices[from
                            .place(start, slice.bits)
                            .expect("a slice that was asked for")];
                        match from.constant {
                            Some(c) => literal_slice(body, slice.ty, c)?,
                            None => Value::temp(from.temp),
                        }
                    }
                };
                vector::push(&mut pairs, body.operands[phi.extra_first as usize + 2 * e])?;
                vector::push(&mut pairs, value)?;
            }
            let first = append_operands(body, &pairs, pairs.len() as u32)?;
            let made = body.temps[slice.temp as usize].def;
            let made = &mut body.instructions[made as usize];
            made.extra_first = first;
            made.extra_count = pairs.len() as u32;
        }
        for rw in &cand.rewrites {
            let slice = &cand.slices[rw.slice_idx];
            let old = body.instructions[rw.id as usize];
            let ty = match rw.kind {
                UseKind::Trunc(ty) => ty,
                UseKind::ZExt => cand.ty,
            };
            let mut replacement = match (slice.constant, rw.kind) {
                (Some(c), _) => {
                    let mut inst = make_instruction(Opcode::Const, ty);
                    inst.ops[0] = literal_slice(body, ty, c)?;
                    inst
                }
                (None, UseKind::Trunc(_)) => {
                    let mut inst = make_instruction(Opcode::Copy, ty);
                    inst.ops[0] = Value::temp(slice.temp);
                    inst
                }
                (None, UseKind::ZExt) => {
                    let mut inst = make_instruction(Opcode::Convert, ty);
                    inst.sub = ConvertOp::ZExt.0;
                    inst.ops[0] = Value::temp(slice.temp);
                    set_convert_source_type(&mut inst, slice.ty);
                    inst
                }
            };
            replacement.result = old.result;
            replacement.next = old.next;
            replacement.location = old.location;
            body.instructions[rw.id as usize] = replacement;
            changed = true;
        }
    }
    Ok(changed)
}

fn literal_slice(body: &mut FunctionBody, ty: Type, bits: u64) -> Result<Value, BadAlloc> {
    integer_value(body, normalize_integer(ty, Literal { low: bits, high: 0 }))
}

fn split_packed_phis_round(body: &mut FunctionBody) -> Result<bool, BadAlloc> {
    let mut cand_of = Vec::new();
    let mut cands = packed_candidates(body, &mut cand_of)?;
    if cands.is_empty() {
        return Ok(false);
    }
    let mut shifts = Vec::new();
    if !classify_packed_uses(body, &mut cands, &cand_of, &mut shifts)? {
        return Ok(false);
    }
    read_slices(&mut cands, &shifts)?;
    find_arms(body, &mut cands, &cand_of)?;
    type_slices(&mut cands)?;
    rewrite_packed_phis(body, &mut cands)
}

pub fn split_packed_phis(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if context.level < 3 || context.body.layout.len() <= 1 {
        return Ok(false);
    }
    // Late in a function, only the promotion of slots makes more of them.
    if context.finishing && !std::mem::take(&mut context.promoted) {
        return Ok(false);
    }
    split_pairs(context)
}

/// The same for the late passes.
pub(super) fn split_pairs(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut changed = false;
    for _ in 0..MAX_ROUNDS {
        if !split_packed_phis_round(&mut context.body)? {
            break;
        }
        changed = true;
    }
    if changed {
        context.invalidate_uses();
        context.invalidate_block_of();
    }
    Ok(changed)
}
