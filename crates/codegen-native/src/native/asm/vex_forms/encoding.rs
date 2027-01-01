use super::asm_model_h::{Register, RegisterBank};
use super::assembler_h::{Assembler, RM, fits_operation};
use super::assembly_parser_h::{Instruction, Operand, OperandKind};
use super::backend_error_h::BackendError;
use super::emitter_cpp::Error;
use super::native_asm_encoding_cpp::from_integer_bits;
use super::native_asm_evex_forms_h::encode_evex_vector_transfer;
use super::native_asm_operands_h::{fail, integer_width, physical, rm};
use super::native_asm_vector_operands_h::{VectorEncodingPlan, prepare_vector_encoding};
use super::registers_h::kNoReg;
use super::x86_asm_model_h::{VexForm, VexLayout as L, vex_fma_forms, vex_forms};

fn emit(
    out: &mut Assembler,
    (form, bits): (&VexForm<'_>, u32),
    reg: u32,
    source: u32,
    operand: &RM,
    opcode: u8,
    (has_immediate, control): (bool, u8),
) -> Result<(), Error> {
    let r = reg & 8 != 0;
    let x = !operand.is_reg && operand.index != kNoReg && operand.index & 8 != 0;
    let b = if operand.is_reg {
        operand.reg & 8 != 0
    } else {
        operand.base != kNoReg && operand.base & 8 != 0
    };
    let payload = ((!source & 15) << 3) as u8 | (if bits == 256 { 4 } else { 0 }) | form.pp;
    if form.map == 1 && form.w == 0 && !x && !b {
        out.byte(0xc5)?;
        out.byte((if r { 0 } else { 0x80 }) | payload)?;
    } else {
        out.byte(0xc4)?;
        out.byte(
            (if r { 0 } else { 0x80 })
                | (if x { 0 } else { 0x40 })
                | (if b { 0 } else { 0x20 })
                | form.map,
        )?;
        out.byte((form.w << 7) | payload)?;
    }
    // The VEX prefix supplies the extensions. ModRM/SIB emits only their low fields.
    let mut low = *operand;
    if low.is_reg {
        low.reg &= 7;
    } else {
        if low.base != kNoReg {
            low.base &= 7;
        }
        if low.index != kNoReg {
            low.index &= 7;
        }
    }
    out.op(
        0,
        false,
        (u32::from(opcode), 1),
        reg & 7,
        &low,
        (false, u32::from(has_immediate)),
    )?;
    if has_immediate {
        out.byte(control)?;
    }
    Ok(())
}

/// A vector register's number, or where a general register or memory is.
fn place(operand: &Operand, inst: &Instruction) -> Result<RM, Error> {
    match operand.kind == OperandKind::Register && operand.reg.bank == RegisterBank::Vector {
        true => Ok(RM::r(operand.reg.number)),
        false => rm(operand, inst),
    }
}

/// An instruction of a scalar that is not in a table: its form, without its
/// name, and its operands.
type Scalar = (VexForm<'static>, VectorEncodingPlan);

fn scalar([opcode, pp, w]: [u8; 3], memory_bits: u32, operands: (RM, u32, RM)) -> Scalar {
    let form = VexForm {
        mnemonic: b"",
        layout: L::Move,
        opcode,
        map: 1,
        pp,
        w,
        lengths: 0,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let (reg, source, other) = operands;
    let plan = VectorEncodingPlan {
        bits: 128,
        memory_bits,
        reg: u32::from(reg.reg),
        source,
        other,
        opcode,
        control: 0,
        has_immediate: false,
    };
    (form, plan)
}

fn scalar_move(inst: &Instruction) -> Result<Scalar, Error> {
    let bits = if inst.mnemonic.as_bytes() == b"vmovd" {
        32
    } else {
        64
    };
    if inst.prefix != 0 || inst.operands.len() != 2 {
        return fail(
            inst,
            b"scalar move requires two operands including an XMM register",
        );
    }
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    let load = dst.kind == OperandKind::Register && dst.reg.bank == RegisterBank::Vector;
    let reg = if load { dst } else { src };
    let other = if load { src } else { dst };
    let integer = other.kind == OperandKind::Register && other.reg.bank == RegisterBank::Gpr;
    let memory = other.kind == OperandKind::Memory;
    let vector = other.kind == OperandKind::Register
        && other.reg.bank == RegisterBank::Vector
        && other.bits == 128;
    if reg.kind != OperandKind::Register
        || reg.reg.bank != RegisterBank::Vector
        || reg.bits != 128
        || !(if integer {
            other.bits == bits
        } else if memory {
            other.bits == 0 || other.bits == bits
        } else {
            bits == 64 && vector
        })
    {
        return fail(inst, b"invalid VEX scalar move operand width");
    }
    let qword_vector = bits == 64 && !integer;
    let opcode = if qword_vector {
        if load { 0x7e } else { 0xd6 }
    } else if load {
        0x6e
    } else {
        0x7e
    };
    let mut encoding = [
        opcode,
        if qword_vector && load { 2 } else { 1 },
        u8::from(bits == 64 && integer),
    ];
    let (mut reg, mut other) = (place(reg, inst)?, place(other, inst)?);
    if vector && reg.reg < 8 && matches!(other.reg, 8..16) {
        // The store has the shorter prefix.
        std::mem::swap(&mut other.reg, &mut reg.reg);
        encoding = [0xd6, 1, 0];
    }
    Ok(scalar(encoding, u32::from(bits), (reg, 0, other)))
}

/// The form and operands of `inst`, if it moves a scalar, or converts one from
/// or to an integer, for a prefix of `version`: VEX or EVEX.
pub fn scalar_form(inst: &Instruction, version: Prefix) -> Result<Option<Scalar>, Error> {
    if !matches!(inst.mnemonic.as_bytes(), b"vmovd" | b"vmovq") {
        return convert_integer(inst, version);
    }
    let (mut form, plan) = scalar_move(inst)?;
    if version == Prefix::Evex && inst.mnemonic.as_bytes() == b"vmovq" {
        form.w = 1;
    }
    Ok(Some((form, plan)))
}

/// What an instruction begins with.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Prefix {
    Vex,
    Evex,
}

fn rotate_immediate(out: &mut Assembler, inst: &Instruction, suffix: u16) -> Result<(), Error> {
    if inst.prefix != 0
        || inst.operands.len() != 3
        || inst.operands[0].kind != OperandKind::Register
        || inst.operands[2].kind != OperandKind::Immediate
        || !fits_operation(inst.operands[2].immediate as i64, 1)
    {
        return fail(
            inst,
            b"rorx requires a register destination, an integer source and a byte count",
        );
    }
    let bits = integer_width(inst, suffix, 5)?;
    if bits != 32 && bits != 64 {
        return fail(inst, b"rorx requires 32-bit or 64-bit operands");
    }
    let form = VexForm {
        mnemonic: b"",
        layout: L::Move,
        opcode: 0xf0,
        map: 3,
        pp: 3,
        w: u8::from(bits == 64),
        lengths: 0,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let src = rm(&inst.operands[1], inst)?;
    let dst = physical(&inst.operands[0].reg, inst)?;
    emit(
        out,
        (&form, bits),
        u32::from(dst),
        0,
        &src,
        form.opcode,
        (true, inst.operands[2].immediate as u8),
    )
}

/// `vcvtsi2ss`, `vcvttsd2si` and their kind. The width of the integer, which
/// a suffix or a register tells, is a bit of the prefix.
fn convert_integer(inst: &Instruction, version: Prefix) -> Result<Option<Scalar>, Error> {
    let name = inst.mnemonic.as_bytes();
    let (stem, suffix) = match name {
        [stem @ .., b'l'] => (stem, 32),
        [stem @ .., b'q'] => (stem, 64),
        _ => (name, 0),
    };
    let (opcode, pp, scalar_bits) = match stem {
        b"vcvtsi2ss" => (0x2a, 2, 0),
        b"vcvtsi2sd" => (0x2a, 3, 0),
        b"vcvtss2si" => (0x2d, 2, 32),
        b"vcvttss2si" => (0x2c, 2, 32),
        b"vcvtsd2si" => (0x2d, 3, 64),
        b"vcvttsd2si" => (0x2c, 3, 64),
        b"vcvtusi2ss" => (0x7b, 2, 0),
        b"vcvtusi2sd" => (0x7b, 3, 0),
        b"vcvtss2usi" => (0x79, 2, 32),
        b"vcvttss2usi" => (0x78, 2, 32),
        b"vcvtsd2usi" => (0x79, 3, 64),
        b"vcvttsd2usi" => (0x78, 3, 64),
        _ => return Ok(None),
    };
    let from_integer = scalar_bits == 0;
    if inst.prefix != 0 || inst.operands.len() != if from_integer { 3 } else { 2 } {
        return fail(inst, b"incorrect operands for a VEX conversion");
    }
    let [dst, .., src] = &inst.operands[..] else {
        return fail(inst, b"incorrect operands for a VEX conversion");
    };
    let vector = |operand: &Operand| {
        operand.kind == OperandKind::Register
            && operand.reg.bank == RegisterBank::Vector
            && operand.bits == 128
    };
    let integer = if from_integer { src } else { dst };
    let bits = from_integer_bits(inst, integer, suffix);
    let register = integer.kind == OperandKind::Register
        && integer.reg.bank == RegisterBank::Gpr
        && integer.bits == bits;
    let memory = |bits| src.kind == OperandKind::Memory && (src.bits == 0 || src.bits == bits);
    let valid = if from_integer {
        vector(dst) && vector(&inst.operands[1]) && (register || memory(bits))
    } else {
        register && (vector(src) || memory(scalar_bits))
    };
    if !valid || !matches!(bits, 32 | 64) {
        return fail(inst, b"invalid operands for a VEX conversion");
    }
    // Only AVX-512 converts unsigned integers.
    if version == Prefix::Vex && opcode >= 0x78 {
        return Ok(None);
    }
    let source = match from_integer {
        true => u32::from(inst.operands[1].reg.number),
        false => 0,
    };
    let memory_bits = if from_integer { bits } else { scalar_bits };
    Ok(Some(scalar(
        [opcode, pp, u8::from(bits == 64)],
        u32::from(memory_bits),
        (place(dst, inst)?, source, place(src, inst)?),
    )))
}

/// The AVX2 gathers: destination, memory indexed by a vector (VSIB), mask.
fn gather(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    const FORMS: [(&[u8], u8, u8); 8] = [
        (b"vpgatherdd", 0x90, 0),
        (b"vpgatherdq", 0x90, 1),
        (b"vpgatherqd", 0x91, 0),
        (b"vpgatherqq", 0x91, 1),
        (b"vgatherdps", 0x92, 0),
        (b"vgatherdpd", 0x92, 1),
        (b"vgatherqps", 0x93, 0),
        (b"vgatherqpd", 0x93, 1),
    ];
    let name = inst.mnemonic.as_bytes();
    let Some(&(_, opcode, w)) = FORMS.iter().find(|row| row.0 == name) else {
        return Ok(false);
    };
    let vector = |operand: &Operand| {
        operand.kind == OperandKind::Register && operand.reg.bank == RegisterBank::Vector
    };
    if inst.prefix != 0
        || inst.operands.len() != 3
        || !vector(&inst.operands[0])
        || !vector(&inst.operands[2])
        || inst.operands[1].kind != OperandKind::Memory
        || !inst.operands[1].address.has_base
        || !inst.operands[1].address.has_index
        || inst.operands[1].address.index.bank != RegisterBank::Vector
    {
        return fail(
            inst,
            b"gather requires a vector, a vector-indexed memory operand and a mask",
        );
    }
    let form = VexForm {
        mnemonic: b"",
        layout: L::Move,
        opcode,
        map: 2,
        pp: 1,
        w,
        lengths: 0,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let bits = inst.operands[0]
        .reg
        .bits
        .max(inst.operands[1].address.index.bits);
    let memory = rm(&inst.operands[1], inst)?;
    emit(
        out,
        (&form, u32::from(bits)),
        u32::from(inst.operands[0].reg.number),
        u32::from(inst.operands[2].reg.number),
        &memory,
        opcode,
        (false, 0),
    )?;
    Ok(true)
}

/// Whether `form` is the one that `inst` means, of two with its name.
fn suits(form: &VexForm<'_>, inst: &Instruction) -> bool {
    let kind = |operand: Option<&Operand>, kind| operand.is_some_and(|it| it.kind == kind);
    match form.layout {
        L::UnaryImm => kind(inst.operands.last(), OperandKind::Immediate),
        L::Lane => kind(inst.operands.first(), OperandKind::Register),
        _ => true,
    }
}

pub fn encode_bmi_form(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    let name = inst.mnemonic.as_bytes();
    if matches!(name, b"rorx" | b"rorxl" | b"rorxq") {
        rotate_immediate(
            out,
            inst,
            if name.len() == 4 {
                0
            } else if name.last() == Some(&b'q') {
                64
            } else {
                32
            },
        )?;
        return Ok(true);
    }
    // Name, pp, opcode, and the index of the operand that VEX.vvvv names.
    const FORMS: [(&[u8], u8, u8, usize); 8] = [
        (b"andn", 0, 0xf2, 1),
        (b"bextr", 0, 0xf7, 2),
        (b"bzhi", 0, 0xf5, 2),
        (b"pdep", 3, 0xf5, 1),
        (b"pext", 2, 0xf5, 1),
        (b"sarx", 2, 0xf7, 2),
        (b"shlx", 1, 0xf7, 2),
        (b"shrx", 3, 0xf7, 2),
    ];
    let Some(&(stem, prefix, opcode, reg)) = FORMS.iter().find(|row| {
        name.strip_prefix(row.0)
            .is_some_and(|suffix| matches!(suffix, b"" | b"l" | b"q"))
    }) else {
        return Ok(false);
    };
    let other = 3 - reg;
    if inst.prefix != 0
        || inst.operands.len() != 3
        || inst.operands[0].kind != OperandKind::Register
        || inst.operands[reg].kind != OperandKind::Register
    {
        return fail(inst, b"BMI instruction requires a register destination, register source and register or memory source");
    }
    let suffix = if name.len() == stem.len() {
        0
    } else if name.last() == Some(&b'q') {
        64
    } else {
        32
    };
    let bits = integer_width(inst, suffix, 5)?;
    if bits != 32 && bits != 64 {
        return fail(inst, b"BMI instruction requires 32-bit or 64-bit operands");
    }
    let form = VexForm {
        mnemonic: b"",
        layout: L::Move,
        opcode,
        map: 2,
        pp: prefix,
        w: u8::from(bits == 64),
        lengths: 0,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let other = rm(&inst.operands[other], inst)?;
    let reg = physical(&inst.operands[reg].reg, inst)?;
    let dst = physical(&inst.operands[0].reg, inst)?;
    emit(
        out,
        (&form, bits),
        u32::from(dst),
        u32::from(reg),
        &other,
        form.opcode,
        (false, 0),
    )?;
    Ok(true)
}

pub fn encode_vex_plan(
    out: &mut Assembler,
    form: &VexForm<'_>,
    plan: &VectorEncodingPlan,
) -> Result<(), Error> {
    emit(
        out,
        (form, plan.bits),
        plan.reg,
        plan.source,
        &plan.other,
        plan.opcode,
        (plan.has_immediate, plan.control),
    )
}

pub fn encode_assembly_vector_transfer(
    out: &mut Assembler,
    reg: &Register,
    memory: &RM,
    store: bool,
    bytes: u32,
) -> Result<(), Error> {
    if reg.bits == 512 || reg.number >= 16 {
        encode_evex_vector_transfer(out, reg, memory, store, bytes)?;
        return Ok(());
    }
    if reg.bank != RegisterBank::Vector
        || reg.number >= 16
        || (reg.bits != 128 && reg.bits != 256)
        || reg.offset != 0
        || memory.is_reg
    {
        return Err(BackendError::from_cstr(c"invalid assembly vector transfer")?.into());
    }
    if !store && bytes == 32 {
        return load_halves(out, reg, memory);
    }
    let scalar = bytes < 16;
    let form = VexForm {
        mnemonic: b"transfer",
        layout: L::Move,
        opcode: if scalar { 0x10 } else { 0x6f },
        map: 1,
        pp: if bytes == 8 { 3 } else { 2 },
        w: 0,
        lengths: 3,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let opcode = if scalar {
        if store { 0x11 } else { 0x10 }
    } else if store {
        0x7f
    } else {
        0x6f
    };
    emit(
        out,
        (&form, u32::from(reg.bits)),
        u32::from(reg.number),
        0,
        memory,
        opcode,
        (false, 0),
    )
}

/// Loads 32 bytes as two halves, `vmovdqu` and `vinsertf128`. They were
/// written as halves in most cases, which one load would have to wait for
/// until both have left the store buffer.
fn load_halves(out: &mut Assembler, reg: &Register, memory: &RM) -> Result<(), Error> {
    let number = u32::from(reg.number);
    let form = |opcode, map, pp| VexForm {
        mnemonic: b"transfer",
        layout: L::Move,
        opcode,
        map,
        pp,
        w: 0,
        lengths: 3,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let (low, high) = (form(0x6f, 1, 2), form(0x18, 3, 1));
    emit(out, (&low, 128), number, 0, memory, low.opcode, (false, 0))?;
    let mut upper = *memory;
    upper.disp += 16;
    emit(
        out,
        (&high, 256),
        number,
        number,
        &upper,
        high.opcode,
        (true, 1),
    )
}

pub fn encode_vex_form(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    let mnemonic = inst.mnemonic.as_bytes();
    if let Some((form, plan)) = scalar_form(inst, Prefix::Vex)? {
        encode_vex_plan(out, &form, &plan)?;
        return Ok(true);
    }
    if mnemonic == b"vzeroupper" || mnemonic == b"vzeroall" {
        if !inst.operands.is_empty() || inst.prefix != 0 {
            return fail(inst, b"VEX zero operation takes no operands or prefixes");
        }
        out.byte(0xc5)?;
        out.byte(if mnemonic == b"vzeroupper" {
            0xf8
        } else {
            0xfc
        })?;
        out.byte(0x77)?;
        return Ok(true);
    }
    if gather(out, inst)? {
        return Ok(true);
    }
    let mut forms = vex_forms();
    for _family in 0..2 {
        for (at, form) in forms.iter().enumerate() {
            let named = |form: &VexForm<'_>| mnemonic == form.mnemonic;
            if named(form) && (suits(form, inst) || !forms[at + 1..].iter().any(named)) {
                if inst.prefix != 0 {
                    return fail(inst, b"legacy instruction prefix is invalid before VEX");
                }
                let plan = prepare_vector_encoding(inst, form, 16)?;
                // W selects whether ModRM names the multiplier or the addend.
                if form.layout == L::Fma4 && inst.operands[2].kind == OperandKind::Memory {
                    let mut multiplier = *form;
                    multiplier.w = 0;
                    encode_vex_plan(out, &multiplier, &plan)?;
                } else {
                    encode_vex_plan(out, form, &plan)?;
                }
                return Ok(true);
            }
        }
        forms = vex_fma_forms();
    }
    Ok(false)
}
