//! The instructions of AMX: tile configuration, rows between memory and
//! tiles, and products of tiles.

use super::asm_model_h::RegisterBank;
use super::assembler_h::{Assembler, RM, fits_i8};
use super::assembly_parser_h::{Instruction, Operand, OperandKind};
use super::emitter_cpp::Error;
use super::native_asm_operands_h::{fail, rm};
use super::native_asm_vector_operands_h::VectorEncodingPlan;
use super::native_asm_vex_forms_h::encode_vex_plan;
use super::registers_h::kNoReg;
use super::x86_asm_model_h::{VexForm, VexLayout};

/// How an instruction takes its operands.
#[derive(Clone, Copy)]
enum Takes {
    Nothing,
    /// 64 bytes of memory.
    Configuration,
    /// The tile that ModRM.reg names.
    Tile,
    /// A tile, and memory whose index register is the stride of its rows.
    Load,
    Store,
    /// The accumulating tile, then the factors.
    Product,
}

struct TileForm {
    mnemonic: &'static [u8],
    takes: Takes,
    opcode: u8,
    /// The prefix that VEX stands for: none, 66, f3 or f2.
    pp: u8,
}

const fn form(mnemonic: &'static [u8], takes: Takes, opcode: u8, pp: u8) -> TileForm {
    TileForm {
        mnemonic,
        takes,
        opcode,
        pp,
    }
}

static kTileForms: [TileForm; 13] = [
    form(b"ldtilecfg", Takes::Configuration, 0x49, 0),
    form(b"sttilecfg", Takes::Configuration, 0x49, 1),
    form(b"tilerelease", Takes::Nothing, 0x49, 0),
    form(b"tilezero", Takes::Tile, 0x49, 3),
    form(b"tileloadd", Takes::Load, 0x4b, 3),
    form(b"tileloaddt1", Takes::Load, 0x4b, 1),
    form(b"tilestored", Takes::Store, 0x4b, 2),
    form(b"tdpbssd", Takes::Product, 0x5e, 3),
    form(b"tdpbsud", Takes::Product, 0x5e, 2),
    form(b"tdpbusd", Takes::Product, 0x5e, 1),
    form(b"tdpbuud", Takes::Product, 0x5e, 0),
    form(b"tdpbf16ps", Takes::Product, 0x5c, 2),
    form(b"tdpfp16ps", Takes::Product, 0x5c, 3),
];

/// The opcode map that every one of these instructions is in.
const MAP: u8 = 2;

fn tile(operand: &Operand, inst: &Instruction) -> Result<u32, Error> {
    if operand.kind != OperandKind::Register || operand.reg.bank != RegisterBank::Tile {
        return fail(inst, b"expected tile register tmm0..tmm7");
    }
    Ok(u32::from(operand.reg.number))
}

fn memory(operand: &Operand, inst: &Instruction) -> Result<RM, Error> {
    if operand.kind != OperandKind::Memory || operand.bits != 0 {
        return fail(inst, b"invalid tile memory operand or explicit width");
    }
    rm(operand, inst)
}

/// The rows of tile `reg` are at `place`, which always has a SIB byte: a
/// place without an index register has a stride of zero.
fn rows(
    out: &mut Assembler,
    form: &TileForm,
    reg: u32,
    place: &RM,
    inst: &Instruction,
) -> Result<(), Error> {
    if place.ip_relative || (place.base == kNoReg && place.index == kNoReg) {
        return fail(inst, b"a tile's rows need a base or an index register");
    }
    if place.index != kNoReg {
        return encode(out, form, reg, 0, place);
    }
    if place.address32 {
        out.byte(0x67)?;
    }
    let base = place.base & 7;
    out.byte(0xc4)?;
    out.byte(0xc0 | (if place.base & 8 != 0 { 0 } else { 0x20 }) | MAP)?;
    out.byte(0x78 | form.pp)?;
    out.byte(form.opcode)?;
    let mode = if place.disp == 0 && base != 5 {
        0
    } else if fits_i8(place.disp) {
        1
    } else {
        2
    };
    out.byte((mode << 6) | ((reg as u8) << 3) | 4)?;
    out.byte(0x20 | base)?;
    match mode {
        0 => Ok(()),
        1 => out.imm(place.disp, 1).map_err(Error::from),
        _ => out.imm(place.disp, 4).map_err(Error::from),
    }
}

fn encode(
    out: &mut Assembler,
    form: &TileForm,
    reg: u32,
    source: u32,
    other: &RM,
) -> Result<(), Error> {
    let vex = VexForm {
        mnemonic: form.mnemonic,
        layout: VexLayout::Move,
        opcode: form.opcode,
        map: MAP,
        pp: form.pp,
        w: 0,
        lengths: 1,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let plan = VectorEncodingPlan {
        bits: 128,
        memory_bits: 0,
        reg,
        source,
        other: *other,
        opcode: form.opcode,
        control: 0,
        has_immediate: false,
    };
    encode_vex_plan(out, &vex, &plan)
}

pub fn encode_tile_form(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    let name = inst.mnemonic.as_bytes();
    let Some(form) = kTileForms.iter().find(|form| form.mnemonic == name) else {
        return Ok(false);
    };
    let count = match form.takes {
        Takes::Nothing => 0,
        Takes::Configuration | Takes::Tile => 1,
        Takes::Load | Takes::Store => 2,
        Takes::Product => 3,
    };
    if inst.prefix != 0 || inst.operands.len() != count {
        return fail(inst, b"incorrect tile operand count or prefix");
    }
    let operands = &inst.operands;
    match form.takes {
        Takes::Nothing => encode(out, form, 0, 0, &RM::r(0))?,
        Takes::Configuration => {
            let place = memory(&operands[0], inst)?;
            encode(out, form, 0, 0, &place)?;
        }
        Takes::Tile => encode(out, form, tile(&operands[0], inst)?, 0, &RM::r(0))?,
        Takes::Load | Takes::Store => {
            let (reg, place) = match form.takes {
                Takes::Load => (&operands[0], &operands[1]),
                _ => (&operands[1], &operands[0]),
            };
            let reg = tile(reg, inst)?;
            rows(out, form, reg, &memory(place, inst)?, inst)?;
        }
        Takes::Product => {
            let [sum, left, right] = [&operands[0], &operands[1], &operands[2]];
            let (sum, left, right) = (tile(sum, inst)?, tile(left, inst)?, tile(right, inst)?);
            if sum == left || sum == right || left == right {
                return fail(inst, b"a product needs three different tiles");
            }
            encode(out, form, sum, right, &RM::r(left as u8))?;
        }
    }
    Ok(true)
}
