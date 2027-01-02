use super::asm_model_h::RegisterBank;
use super::assembler_h::RM;
use super::assembly_parser_h::{Instruction, Operand, OperandKind};
use super::emitter_cpp::Error;
use super::native_asm_operands_h::{fail, mask_register, rm};
use super::native_asm_vector_operands_h::VectorEncodingPlan;
use super::x86_asm_model_h::{VexForm, VexLayout as L};

fn vector(
    operand: &Operand,
    bits: u32,
    inst: &Instruction,
    register_count: u32,
) -> Result<u32, Error> {
    if operand.kind != OperandKind::Register
        || operand.reg.bank != RegisterBank::Vector
        || u32::from(operand.reg.number) >= register_count
        || u32::from(operand.bits) != bits
    {
        return fail(
            inst,
            b"vector register view is incompatible with this instruction form",
        );
    }
    Ok(u32::from(operand.reg.number))
}

fn location(
    operand: &Operand,
    register_bits: u32,
    memory_bits: u32,
    inst: &Instruction,
    register_count: u32,
) -> Result<RM, Error> {
    if operand.kind == OperandKind::Register {
        return Ok(RM::r(
            vector(operand, register_bits, inst, register_count)? as u8
        ));
    }
    if operand.kind != OperandKind::Memory
        || (operand.bits != 0 && u32::from(operand.bits) != memory_bits)
    {
        return fail(inst, b"invalid VEX memory operand or explicit width");
    }
    rm(operand, inst)
}

fn immediate(operand: &Operand, inst: &Instruction) -> Result<u8, Error> {
    let value = operand.immediate as i64;
    if operand.kind != OperandKind::Immediate || !(-128..=255).contains(&value) {
        return fail(inst, b"VEX control immediate must fit one byte");
    }
    Ok(value as u8)
}

fn width(inst: &Instruction, form: &VexForm<'_>) -> Result<u32, Error> {
    if inst.operands.len() < 2 {
        return fail(inst, b"VEX instruction requires operands");
    }
    let operand = if form.layout == L::Extract
        || form.layout == L::ExtractInteger
        || form.layout == L::Mask
        || matches!(form.layout, L::CompareMask | L::TestMask | L::ClassMask)
        || matches!(form.layout, L::Lane | L::Narrow | L::NarrowImm)
        || matches!(form.layout, L::Truncate | L::ToMask)
        || inst.operands[0].kind == OperandKind::Memory
    {
        &inst.operands[1]
    } else {
        &inst.operands[0]
    };
    // The name `vcvtpd2psx` tells what memory without a size has, and a
    // broadcast its number of elements.
    let bits = match (form.layout, operand.bits, form.lengths) {
        (L::Narrow | L::ClassMask, _, _) if operand.broadcast != 0 => {
            u32::from(operand.broadcast) * u32::from(form.memory_bits)
        }
        (L::Narrow, 0, 1) => 128,
        (L::Narrow, 0, 2) => 256,
        // (Only 512 bits become 256.)
        (L::Narrow, 0, _) if inst.operands[0].bits == 256 => 512,
        // (So do the name of a class, and its size in memory.)
        (L::ClassMask, _, 1) => 128,
        (L::ClassMask, _, 2) => 256,
        (L::ClassMask, _, 4) => 512,
        (_, bits, _) => u32::from(bits),
    };
    if !matches!(bits, 128 | 256 | 512)
        || form.lengths
            & (if bits == 128 {
                1
            } else if bits == 256 {
                2
            } else {
                4
            })
            == 0
    {
        return fail(inst, b"unsupported vector width for this VEX instruction");
    }
    Ok(bits)
}

/// A lane of `bits` in a general register or in memory. A register of 64 bits
/// may hold a smaller lane, except that `vpinsrd` and `vpextrd` have another
/// form for it.
fn lane(operand: &Operand, bits: u32, form: &VexForm<'_>, inst: &Instruction) -> Result<RM, Error> {
    let own = u32::from(operand.bits);
    let exact = matches!(form.opcode, 0x16 | 0x22);
    let valid = match operand.kind {
        OperandKind::Register => {
            operand.reg.bank == RegisterBank::Gpr && (own == bits.max(32) || (own == 64 && !exact))
        }
        OperandKind::Memory => own == 0 || own == bits,
        _ => false,
    };
    if !valid {
        return fail(
            inst,
            b"a vector lane requires an integer register or memory of its size",
        );
    }
    rm(operand, inst)
}

/// The operands of an instruction that moves or converts a part of a vector:
/// a lane, a half, the lanes of a mask, or twice as much as fits the result.
fn prepare_partial_vector(
    inst: &Instruction,
    form: &VexForm<'_>,
    (bits, memory_bits): (u32, u32),
    register_count: u32,
) -> Result<VectorEncodingPlan, Error> {
    let operands = &inst.operands;
    let (dst, src) = (&operands[0], &operands[1]);
    let reg;
    let mut source = 0;
    let other;
    let mut opcode = form.opcode;
    let mut control = 0;
    let mut has_immediate = false;
    if form.layout == L::InsertInteger {
        if operands.len() != 4 {
            return fail(inst, b"incorrect VEX operand count");
        }
        reg = vector(dst, bits, inst, register_count)?;
        source = vector(src, bits, inst, register_count)?;
        other = lane(&operands[2], memory_bits, form, inst)?;
        has_immediate = true;
        control = immediate(&operands[3], inst)?;
    } else if form.layout == L::Lane {
        if operands.len() != 3 {
            return fail(inst, b"vector extraction requires three operands");
        }
        reg = u32::from(lane(dst, memory_bits, form, inst)?.reg);
        other = RM::r(vector(src, bits, inst, register_count)? as u8);
        has_immediate = true;
        control = immediate(&operands[2], inst)?;
    } else if form.layout == L::Registers {
        if operands.len() != usize::from(form.group) {
            return fail(inst, b"incorrect VEX operand count");
        }
        reg = vector(dst, bits, inst, register_count)?;
        let [.., last] = &operands[..] else {
            return fail(inst, b"incorrect VEX operand count");
        };
        if operands.len() == 3 {
            source = vector(src, bits, inst, register_count)?;
        }
        other = RM::r(vector(last, bits, inst, register_count)? as u8);
    } else if matches!(form.layout, L::Truncate | L::Compress) {
        if operands.len() != 2 {
            return fail(inst, b"incorrect VEX operand count");
        }
        reg = vector(src, bits, inst, register_count)?;
        other = location(dst, memory_bits.max(128), memory_bits, inst, register_count)?;
    } else if form.layout == L::Expand {
        if operands.len() != 2 {
            return fail(inst, b"incorrect VEX operand count");
        }
        reg = vector(dst, bits, inst, register_count)?;
        other = location(src, bits, memory_bits, inst, register_count)?;
    } else if form.layout == L::ClassMask {
        if operands.len() != 3 {
            return fail(inst, b"incorrect VEX operand count");
        }
        reg = mask_register(dst, inst)?;
        other = location(src, bits, memory_bits, inst, register_count)?;
        has_immediate = true;
        control = immediate(&operands[2], inst)?;
    } else if matches!(form.layout, L::FromMask | L::ToMask) {
        if operands.len() != 2 {
            return fail(inst, b"incorrect VEX operand count");
        }
        (reg, other) = match form.layout {
            L::FromMask => (
                vector(dst, bits, inst, register_count)?,
                RM::r(mask_register(src, inst)? as u8),
            ),
            _ => (
                mask_register(dst, inst)?,
                RM::r(vector(src, bits, inst, register_count)? as u8),
            ),
        };
    } else if matches!(form.layout, L::Half | L::MaskedMove) {
        // Memory comes last, or first in a store. A half that is loaded takes
        // the other one from a register.
        let store = dst.kind == OperandKind::Memory;
        let half_stored = store && form.layout == L::Half;
        if operands.len() != if half_stored { 2 } else { 3 } {
            return fail(inst, b"incorrect VEX operand count");
        }
        let place = if store { dst } else { &operands[2] };
        if place.kind != OperandKind::Memory {
            return fail(inst, b"this vector move requires memory");
        }
        other = location(place, bits, memory_bits, inst, register_count)?;
        let vectors = if store {
            &operands[1..]
        } else {
            &operands[..2]
        };
        let mut numbers = [0; 2];
        for (number, operand) in numbers.iter_mut().zip(vectors) {
            *number = vector(operand, bits, inst, register_count)?;
        }
        (reg, source) = match store && !half_stored {
            true => (numbers[1], numbers[0]),
            false => (numbers[0], numbers[1]),
        };
        if store {
            opcode += if half_stored { 1 } else { 2 };
        }
    } else {
        has_immediate = form.layout == L::NarrowImm;
        if operands.len() != if has_immediate { 3 } else { 2 } {
            return fail(inst, b"incorrect VEX operand count");
        }
        if has_immediate {
            reg = vector(src, bits, inst, register_count)?;
            other = location(dst, memory_bits.max(128), memory_bits, inst, register_count)?;
            control = immediate(&operands[2], inst)?;
        } else {
            let half = if bits == 512 { 256 } else { 128 };
            reg = vector(dst, half, inst, register_count)?;
            other = location(src, bits, memory_bits, inst, register_count)?;
        }
    }
    Ok(VectorEncodingPlan {
        bits,
        memory_bits,
        reg,
        source,
        other,
        opcode,
        control,
        has_immediate,
    })
}

pub fn prepare_vector_encoding(
    inst: &Instruction,
    form: &VexForm<'_>,
    register_count: u32,
) -> Result<VectorEncodingPlan, Error> {
    let bits = width(inst, form)?;
    let memory_bits = if matches!(form.layout, L::Widen | L::NarrowImm) {
        u32::from(form.memory_bits) * (bits / 128)
    } else if form.layout == L::Duplicate && bits == 128 {
        64
    } else if form.layout == L::Truncate {
        bits / u32::from(form.group)
    } else if form.memory_bits != 0 {
        u32::from(form.memory_bits)
    } else {
        bits
    };
    if form.layout >= L::Narrow && form.layout <= L::MaskedMove {
        return prepare_partial_vector(inst, form, (bits, memory_bits), register_count);
    }
    let operands = &inst.operands;
    let dst = &operands[0];
    let src = &operands[1];
    let mut reg;
    let mut source = 0;
    let mut other;
    let mut opcode = form.opcode;
    let mut control = 0;
    let mut has_immediate = false;
    let scalar_merge = form.layout == L::ScalarMove && operands.len() == 3;
    if form.layout == L::Nds
        || form.layout == L::NdsImm
        || matches!(form.layout, L::CompareMask | L::TestMask)
        || form.layout == L::NdsMask
        || form.layout == L::Insert
        || scalar_merge
    {
        has_immediate = matches!(
            form.layout,
            L::NdsImm | L::NdsMask | L::Insert | L::CompareMask
        );
        if operands.len() != if has_immediate { 4 } else { 3 } {
            return fail(inst, b"incorrect VEX operand count");
        }
        reg = if matches!(form.layout, L::CompareMask | L::TestMask) {
            mask_register(dst, inst)?
        } else {
            vector(dst, bits, inst, register_count)?
        };
        source = vector(src, bits, inst, register_count)?;
        let other_bits = if form.layout == L::Insert {
            memory_bits
        } else {
            bits
        };
        other = location(&operands[2], other_bits, memory_bits, inst, register_count)?;
        if scalar_merge && operands[2].kind != OperandKind::Register {
            return fail(inst, b"three-operand scalar move requires registers");
        }
        if form.layout == L::NdsMask {
            control = (vector(&operands[3], bits, inst, register_count)? << 4) as u8;
        } else if has_immediate {
            control = immediate(&operands[3], inst)?;
        }
    } else if form.layout == L::BroadcastGpr {
        if operands.len() != 2
            || src.kind != OperandKind::Register
            || src.reg.bank != RegisterBank::Gpr
            || src.reg.number >= 16
            || src.bits != if form.w != 0 { 64 } else { 32 }
            || src.reg.offset != 0
        {
            return fail(
                inst,
                b"EVEX broadcast requires a 32-bit general register, or a 64-bit one",
            );
        }
        reg = vector(dst, bits, inst, register_count)?;
        other = rm(src, inst)?;
    } else if form.layout == L::Fma4 {
        if operands.len() != 4 {
            return fail(inst, b"FMA4 requires four operands");
        }
        reg = vector(dst, bits, inst, register_count)?;
        source = vector(src, bits, inst, register_count)?;
        let memory_multiplier = operands[2].kind == OperandKind::Memory;
        other = location(
            &operands[if memory_multiplier { 2 } else { 3 }],
            bits,
            memory_bits,
            inst,
            register_count,
        )?;
        control = (vector(
            &operands[if memory_multiplier { 3 } else { 2 }],
            bits,
            inst,
            register_count,
        )? << 4) as u8;
        has_immediate = true;
    } else if form.layout == L::Shift {
        if operands.len() != 3 {
            return fail(inst, b"packed VEX shift requires three operands");
        }
        vector(dst, bits, inst, register_count)?;
        if operands[2].kind == OperandKind::Immediate {
            if register_count == 16 && src.kind != OperandKind::Register {
                return fail(inst, b"VEX immediate shift requires a register source");
            }
            reg = u32::from(form.group);
            source = u32::from(dst.reg.number);
            other = location(src, bits, memory_bits, inst, register_count)?;
            opcode = form.immediate_opcode;
            has_immediate = true;
            control = immediate(&operands[2], inst)?;
        } else {
            if opcode == 0 {
                return fail(inst, b"this packed shift requires an immediate");
            }
            vector(src, bits, inst, register_count)?;
            reg = u32::from(dst.reg.number);
            source = u32::from(src.reg.number);
            other = location(&operands[2], 128, 128, inst, register_count)?;
        }
    } else if matches!(form.layout, L::Extract | L::ExtractInteger) {
        if operands.len() != 3 {
            return fail(inst, b"vector extraction requires three operands");
        }
        reg = vector(src, bits, inst, register_count)?;
        if form.layout == L::ExtractInteger {
            other = lane(dst, memory_bits, form, inst)?;
        } else {
            other = location(dst, memory_bits, memory_bits, inst, register_count)?;
        }
        has_immediate = true;
        control = immediate(&operands[2], inst)?;
    } else if matches!(form.layout, L::Move | L::ScalarMove | L::Load | L::Store) {
        if operands.len() != 2 {
            return fail(inst, b"VEX move requires two operands");
        }
        let store = dst.kind == OperandKind::Memory;
        if form.layout == L::Store && !store {
            return fail(inst, b"non-temporal VEX store requires memory");
        }
        if form.layout == L::Load && (store || src.kind != OperandKind::Memory) {
            return fail(inst, b"non-temporal vector load requires a memory source");
        }
        reg = vector(if store { src } else { dst }, bits, inst, register_count)?;
        other = location(
            if store { dst } else { src },
            bits,
            memory_bits,
            inst,
            register_count,
        )?;
        if form.layout == L::ScalarMove && other.is_reg {
            return fail(inst, b"two-operand scalar VEX move requires memory");
        }
        if store && form.layout != L::Store {
            opcode = opcode.wrapping_add(if opcode == 0x6f { 0x10 } else { 1 });
        }
    } else {
        has_immediate = form.layout == L::UnaryImm;
        if operands.len() != if has_immediate { 3 } else { 2 } {
            return fail(inst, b"incorrect VEX operand count");
        }
        if form.layout == L::Mask {
            if dst.kind != OperandKind::Register
                || dst.reg.bank != RegisterBank::Gpr
                || !matches!(dst.bits, 32 | 64)
                || dst.reg.number >= 16
            {
                return fail(
                    inst,
                    b"VEX mask extraction requires a 32- or 64-bit general register",
                );
            }
            reg = u32::from(dst.reg.number);
            vector(src, bits, inst, register_count)?;
        } else {
            reg = vector(dst, bits, inst, register_count)?;
        }
        other = location(
            src,
            match form.layout {
                L::Broadcast => 128,
                L::Widen => memory_bits.max(128),
                _ => bits,
            },
            memory_bits,
            inst,
            register_count,
        )?;
        if form.layout == L::Broadcast && memory_bits >= 128 && src.kind != OperandKind::Memory {
            return fail(inst, b"128-bit lane broadcast requires memory");
        }
        if has_immediate {
            control = immediate(&operands[2], inst)?;
        }
    }
    // Bidirectional moves can put an extended source in ModRM.reg, keeping
    // the equivalent two-byte VEX prefix when the destination is low.
    if register_count == 16
        && (form.layout == L::Move || form.layout == L::ScalarMove)
        && other.is_reg
        && reg < 8
        && other.reg >= 8
    {
        let previous = reg;
        reg = u32::from(other.reg);
        other.reg = previous as u8;
        opcode = opcode.wrapping_add(if opcode == 0x6f { 0x10 } else { 1 });
    }
    Ok(VectorEncodingPlan {
        bits,
        memory_bits,
        reg,
        source,
        other,
        opcode,
        control,
        has_immediate,
    })
}
