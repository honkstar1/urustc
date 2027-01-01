//! The instructions that read a vector from places of its own for each lane,
//! or write it there: an address whose index is a vector.

use super::asm_model_h::{Register, RegisterBank};
use super::assembler_h::Assembler;
use super::assembly_parser_h::{Encoding, Instruction, Operand, OperandKind, Rounding};
use super::emitter_cpp::Error;
use super::native_asm_evex_forms_h::encode_evex_plan;
use super::native_asm_operands_h::{fail, rm};
use super::native_asm_vector_operands_h::VectorEncodingPlan;
use super::native_asm_vex_forms_h::encode_vex_plan;
use super::x86_asm_model_h::{VexForm, VexLayout};

/// The opcode of `name`, whether it writes, and the bits of an index and of
/// an element.
fn named(name: &[u8]) -> Option<(u8, bool, u32, u32)> {
    let (rest, scatter) = match name {
        [b'v', b'p', rest @ ..] => match rest {
            [b'g', b'a', b't', b'h', b'e', b'r', kind @ ..] => ((0x90, kind), false),
            [b's', b'c', b'a', b't', b't', b'e', b'r', kind @ ..] => ((0xa0, kind), true),
            _ => return None,
        },
        [b'v', b'g', b'a', b't', b'h', b'e', b'r', kind @ ..] => ((0x92, kind), false),
        [b'v', b's', b'c', b'a', b't', b't', b'e', b'r', kind @ ..] => ((0xa2, kind), true),
        _ => return None,
    };
    let (base, kind) = rest;
    let integer = base & 2 == 0;
    let (index, element) = match (kind, integer) {
        (b"dd", true) | (b"dps", false) => (32, 32),
        (b"dq", true) | (b"dpd", false) => (32, 64),
        (b"qd", true) | (b"qps", false) => (64, 32),
        (b"qq", true) | (b"qpd", false) => (64, 64),
        _ => return None,
    };
    Some((base + u8::from(index == 64), scatter, index, element))
}

fn vector(operand: &Operand, bits: u32, count: u8) -> bool {
    operand.kind == OperandKind::Register && holds(&operand.reg, bits, count)
}

fn holds(reg: &Register, bits: u32, count: u8) -> bool {
    reg.bank == RegisterBank::Vector && u32::from(reg.bits) == bits && reg.number < count
}

pub fn encode_gather_form(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    let Some((opcode, scatter, index_bits, element_bits)) = named(inst.mnemonic.as_bytes()) else {
        return Ok(false);
    };
    let operands = &inst.operands;
    if inst.prefix != 0
        || inst.rounding != Rounding::Current
        || !(operands.len() == 2 || (operands.len() == 3 && !scatter))
    {
        return fail(inst, b"incorrect operands for a gather or scatter");
    }
    let (place, value) = match scatter {
        true => (&operands[0], &operands[1]),
        false => (&operands[1], &operands[0]),
    };
    let address = &place.address;
    if place.kind != OperandKind::Memory
        || !address.has_index
        || address.index.bank != RegisterBank::Vector
        || (place.bits != 0 && u32::from(place.bits) != element_bits)
        || value.kind != OperandKind::Register
    {
        return fail(
            inst,
            b"a gather or scatter needs an address with a vector index",
        );
    }
    // As many lanes as fit both the index and the value.
    let wide = index_bits.max(element_bits);
    let lanes = |reg: &Register, bits| u32::from(reg.bits) / bits;
    let bits = match index_bits >= element_bits {
        true => lanes(&address.index, index_bits) * wide,
        false => lanes(&value.reg, element_bits) * wide,
    };
    let avx = operands.len() == 3;
    if inst.encoding == if avx { Encoding::Evex } else { Encoding::Vex } {
        return fail(inst, b"this gather or scatter has another encoding");
    }
    let count = if avx { 16 } else { 32 };
    let value_bits = (bits / wide * element_bits).max(128);
    if !matches!(bits, 128 | 256 | 512)
        || !vector(value, value_bits, count)
        || !holds(&address.index, (bits / wide * index_bits).max(128), count)
    {
        return fail(
            inst,
            b"the vectors of a gather or scatter differ in their lanes",
        );
    }
    let mut plain = place.copy().map_err(|_| crate::compat::BadAlloc)?;
    plain.address.has_index = false;
    let mut other = rm(&plain, inst)?;
    other.index = address.index.number;
    other.scale = address.scale;
    let form = VexForm {
        mnemonic: b"",
        layout: VexLayout::Load,
        opcode,
        map: 2,
        pp: 1,
        w: u8::from(element_bits == 64),
        lengths: 7,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let mut plan = VectorEncodingPlan {
        bits,
        memory_bits: element_bits,
        reg: u32::from(value.reg.number),
        // The upper bank of an index is a bit of the unused register.
        source: u32::from(address.index.number & 16),
        other,
        opcode,
        control: 0,
        has_immediate: false,
    };
    if avx {
        if bits == 512 || !vector(&operands[2], value_bits, 16) || operands.iter().any(masked) {
            return fail(inst, b"a gather of AVX takes its mask from a vector");
        }
        plan.source = u32::from(operands[2].reg.number);
        encode_vex_plan(out, &form, &plan)?;
        return Ok(true);
    }
    let mask = operands[0].mask;
    if mask == 0 || operands[0].zero || masked(&operands[1]) {
        return fail(inst, b"a gather or scatter needs a write mask");
    }
    encode_evex_plan(out, &form, &plan, mask)?;
    Ok(true)
}

fn masked(operand: &Operand) -> bool {
    operand.mask != 0 || operand.zero || operand.broadcast != 0
}
