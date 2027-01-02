use super::asm_model_h::{Register, RegisterBank, kNoId};
use super::assembler_h::{Assembler, RM, fits_i8, kNoLabel};
use super::assembly_parser_h::{Instruction, OperandKind};
use super::backend_error_h::BackendError;
use super::emitter_cpp::Error;
use super::native_asm_operands_h::{fail, rm};
use super::native_asm_vector_operands_h::{VectorEncodingPlan, prepare_vector_encoding};
use super::native_asm_vex_forms_h::{Prefix, scalar_form};
use super::registers_h::kNoReg;
use super::x86_asm_model_h::{
    EvexForm, VexForm, VexLayout as L, evex_element_forms, evex_forms, evex_lane_forms,
    evex_variants, vex_fma_forms, vex_forms, wide_evex_forms,
};

fn required(inst: &Instruction) -> bool {
    for operand in &inst.operands {
        if operand.mask != 0
            || operand.zero
            || operand.broadcast != 0
            || (operand.kind == OperandKind::Register
                && operand.reg.bank == RegisterBank::Vector
                && (operand.bits == 512 || operand.reg.number >= 16))
        {
            return true;
        }
    }
    // What VEX does not have: a shift of memory by an immediate, and 256 bits
    // that a conversion narrows from 512 bits of memory.
    let name = inst.mnemonic.as_bytes();
    let starts = |names: [&[u8]; 3]| names.iter().any(|&prefix| name.starts_with(prefix));
    match &inst.operands[..] {
        [_, source, count] => {
            source.kind == OperandKind::Memory
                && count.kind == OperandKind::Immediate
                && starts([b"vpsll", b"vpsrl", b"vpsra"])
        }
        [result, source] => {
            source.kind == OperandKind::Memory
                && result.bits == 256
                && starts([b"vcvtpd2ps", b"vcvtpd2dq", b"vcvttpd2dq"])
        }
        _ => false,
    }
}

/// Whether `inst` converts an unsigned integer, for which VEX has no form.
fn unsigned(inst: &Instruction) -> bool {
    let name = inst.mnemonic.as_bytes();
    name.starts_with(b"vcvt") && name.windows(3).any(|part| part == b"usi")
}

fn find(inst: &Instruction, force: bool) -> Option<EvexForm> {
    let name = inst.mnemonic.as_bytes();
    let register = |index: usize, bank| {
        inst.operands
            .get(index)
            .is_some_and(|op| op.kind == OperandKind::Register && op.reg.bank == bank)
    };
    let immediate = (inst.operands.last()).is_some_and(|op| op.kind == OperandKind::Immediate);
    let forms = (evex_forms().iter()).chain(evex_lane_forms());
    let forms = forms.chain(evex_element_forms());
    for extra in forms.chain(wide_evex_forms()) {
        if name != extra.form.mnemonic {
            continue;
        }
        // These forms share a mnemonic with VEX. A mask result or a
        // general-register source selects EVEX even at 128 or 256 bits.
        match extra.form.layout {
            L::CompareMask | L::TestMask if !force && !register(0, RegisterBank::Mask) => continue,
            L::BroadcastGpr if !register(1, RegisterBank::Gpr) => continue,
            // `vpermq` has an encoding of its own for a vector of indices.
            L::Nds if immediate => continue,
            _ => return Some(*extra),
        }
    }
    if !force {
        return None;
    }
    for fma in vex_fma_forms() {
        if name == fma.mnemonic {
            let mut form = *fma;
            form.lengths = if fma.memory_bits != 0 { 1 } else { 7 };
            let element_bits = if fma.w != 0 { 64 } else { 32 };
            let flags = if fma.memory_bits != 0 { 3 } else { 7 };
            return Some(EvexForm {
                form,
                element_bits,
                flags,
            });
        }
    }
    let metadata = evex_variants();
    let base = vex_forms();
    for variant in metadata {
        if name == variant.mnemonic {
            for base in base {
                let meant = match base.layout {
                    L::UnaryImm => immediate,
                    L::Lane => register(0, RegisterBank::Gpr),
                    L::Nds => !immediate,
                    _ => true,
                };
                if name == base.mnemonic && meant {
                    let mut form = *base;
                    form.w = variant.w;
                    form.lengths = variant.lengths;
                    return Some(EvexForm {
                        form,
                        element_bits: variant.element_bits,
                        flags: variant.flags,
                    });
                }
            }
        }
    }
    None
}

fn address(out: &mut Assembler, reg: u32, rm: &RM, scale: u32) -> Result<(), Error> {
    let field = ((reg & 7) << 3) as u8;
    if rm.base == kNoReg {
        out.byte(field | 4)?;
        let index = if rm.index == kNoReg { 4 } else { rm.index & 7 };
        let shift = if rm.scale == 8 {
            3
        } else if rm.scale == 4 {
            2
        } else if rm.scale == 2 {
            1
        } else {
            0
        };
        out.byte((shift << 6) | (index << 3) | 5)?;
        out.imm(rm.disp, 4)?;
        return Ok(());
    }
    let compressed = rm.disp % i64::from(scale) == 0 && fits_i8(rm.disp / i64::from(scale));
    let base = rm.base & 7;
    let mode = if rm.disp == 0 && base != 5 {
        0
    } else if compressed {
        1
    } else {
        2
    };
    let sib = rm.index != kNoReg || base == 4;
    out.byte((mode << 6) | field | (if sib { 4 } else { base }))?;
    if sib {
        let index = if rm.index == kNoReg { 4 } else { rm.index & 7 };
        let shift = if rm.scale == 8 {
            3
        } else if rm.scale == 4 {
            2
        } else if rm.scale == 2 {
            1
        } else {
            0
        };
        out.byte((shift << 6) | (index << 3) | base)?;
    }
    if mode == 1 {
        out.imm(rm.disp / i64::from(scale), 1)?;
    } else if mode == 2 {
        out.imm(rm.disp, 4)?;
    }
    Ok(())
}

fn emit(
    out: &mut Assembler,
    form: &EvexForm,
    plan: &VectorEncodingPlan,
    mask: u8,
    zero: bool,
    broadcast: bool,
) -> Result<(), Error> {
    let other = &plan.other;
    let r = plan.reg & 8 != 0;
    let r2 = plan.reg & 16 != 0;
    let x = if other.is_reg {
        other.reg & 16 != 0
    } else {
        other.index != kNoReg && other.index & 8 != 0
    };
    let b = if other.is_reg {
        other.reg & 8 != 0
    } else {
        other.base != kNoReg && other.base & 8 != 0
    };
    out.byte(0x62)?;
    out.byte(
        (if r { 0 } else { 0x80 })
            | (if x { 0 } else { 0x40 })
            | (if b { 0 } else { 0x20 })
            | (if r2 { 0 } else { 0x10 })
            | form.form.map,
    )?;
    out.byte((form.form.w << 7) | (((!plan.source & 15) << 3) as u8) | 4 | form.form.pp)?;
    let length = if plan.bits == 512 {
        2
    } else if plan.bits == 256 {
        1
    } else {
        0
    };
    out.byte(
        (if zero { 0x80 } else { 0 })
            | (length << 5)
            | (if broadcast { 0x10 } else { 0 })
            | (if plan.source & 16 != 0 { 0 } else { 8 })
            | mask,
    )?;
    if other.is_reg || other.symbol != kNoId || other.label != kNoLabel {
        let mut low = *other;
        if low.is_reg {
            low.reg &= 7;
        }
        out.op(
            0,
            false,
            (u32::from(plan.opcode), 1),
            plan.reg & 7,
            &low,
            (false, u32::from(plan.has_immediate)),
        )?;
    } else {
        out.byte(plan.opcode)?;
        address(out, plan.reg, other, plan.memory_bits / 8)?;
    }
    if plan.has_immediate {
        out.byte(plan.control)?;
    }
    Ok(())
}

pub fn encode_evex_vector_transfer(
    out: &mut Assembler,
    reg: &Register,
    memory: &RM,
    store: bool,
    bytes: u32,
) -> Result<(), Error> {
    if reg.bank != RegisterBank::Vector
        || reg.number >= 32
        || !matches!(reg.bits, 128 | 256 | 512)
        || reg.offset != 0
        || memory.is_reg
    {
        return Err(BackendError::from_cstr(c"invalid EVEX assembly vector transfer")?.into());
    }
    let scalar = bytes < 16;
    let form = EvexForm {
        form: VexForm {
            mnemonic: b"transfer",
            layout: L::Move,
            opcode: if scalar { 0x10 } else { 0x6f },
            map: 1,
            pp: if bytes == 8 { 3 } else { 2 },
            w: u8::from(bytes != 4),
            lengths: 7,
            memory_bits: 0,
            immediate_opcode: 0,
            group: 0,
        },
        element_bits: 64,
        flags: 3,
    };
    let plan = VectorEncodingPlan {
        bits: u32::from(reg.bits),
        memory_bits: bytes.wrapping_mul(8),
        reg: u32::from(reg.number),
        source: 0,
        other: *memory,
        opcode: if scalar {
            if store { 0x11 } else { 0x10 }
        } else if store {
            0x7f
        } else {
            0x6f
        },
        control: 0,
        has_immediate: false,
    };
    emit(out, &form, &plan, 0, false, false)
}

/// The gathers and scatters: a masked vector register and memory indexed by a
/// vector (VSIB). AVX2 gathers have three operands and are VEX.
fn gather_or_scatter(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    const NAMES: [&[u8]; 8] = [b"dd", b"dq", b"qd", b"qq", b"dps", b"dpd", b"qps", b"qpd"];
    let name = inst.mnemonic.as_bytes();
    let stem = name.strip_prefix(b"vp").or_else(|| name.strip_prefix(b"v"));
    let Some(stem) = stem else {
        return Ok(false);
    };
    // A gather reads the memory, operand 1; a scatter writes it, operand 0.
    let (suffix, first, memory_at) = match stem.strip_prefix(b"gather") {
        Some(suffix) => (suffix, 0x90, 1),
        None => match stem.strip_prefix(b"scatter") {
            Some(suffix) => (suffix, 0xa0, 0),
            None => return Ok(false),
        },
    };
    let Some(row) = NAMES.iter().position(|&it| it == suffix) else {
        return Ok(false);
    };
    if inst.operands.len() != 2 {
        return Ok(false);
    }
    let (data, memory) = (&inst.operands[1 - memory_at], &inst.operands[memory_at]);
    let destination = &inst.operands[0];
    if inst.prefix != 0
        || data.kind != OperandKind::Register
        || data.reg.bank != RegisterBank::Vector
        || memory.kind != OperandKind::Memory
        || memory.broadcast != 0
        || !memory.address.has_index
        || memory.address.index.bank != RegisterBank::Vector
        || destination.mask == 0
        || destination.zero
        || inst.operands[1].mask != 0
    {
        return fail(
            inst,
            b"gather and scatter require a vector, a vector-indexed memory operand and a mask",
        );
    }
    let index = &memory.address.index;
    let w = (row & 1) as u8;
    let form = EvexForm {
        form: VexForm {
            mnemonic: b"",
            layout: L::Move,
            opcode: first + (row / 2) as u8,
            map: 2,
            pp: 1,
            w,
            lengths: 7,
            memory_bits: 0,
            immediate_opcode: 0,
            group: 0,
        },
        element_bits: 0,
        flags: 1,
    };
    let plan = VectorEncodingPlan {
        bits: u32::from(data.reg.bits.max(index.bits)),
        memory_bits: 32 << w,
        reg: u32::from(data.reg.number),
        // The fifth bit of the index lies where a source register's does.
        source: u32::from(index.number & 16),
        other: rm(memory, inst)?,
        opcode: first + (row / 2) as u8,
        control: 0,
        has_immediate: false,
    };
    emit(out, &form, &plan, destination.mask, false, false)?;
    Ok(true)
}

pub fn encode_evex_form(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    if gather_or_scatter(out, inst)? {
        return Ok(true);
    }
    let force = required(inst);
    let scalar = match force || unsigned(inst) {
        true => scalar_form(inst, Prefix::Evex)?,
        false => None,
    };
    if let Some((form, plan)) = scalar {
        let form = EvexForm {
            form,
            element_bits: 0,
            flags: 0,
        };
        if inst
            .operands
            .iter()
            .any(|it| it.mask != 0 || it.broadcast != 0)
        {
            return fail(inst, b"invalid EVEX destination mask");
        }
        emit(out, &form, &plan, 0, false, false)?;
        return Ok(true);
    }
    let Some(mut form) = find(inst, force) else {
        if force {
            return fail(inst, b"EVEX instruction form is not implemented");
        }
        return Ok(false);
    };
    if inst.prefix != 0 {
        return fail(inst, b"legacy prefix is invalid before EVEX");
    }
    if inst.operands.is_empty() {
        return fail(inst, b"EVEX instruction requires operands");
    }
    let destination = &inst.operands[0];
    if (destination.mask != 0 && form.flags & 1 == 0)
        || (destination.zero
            && (form.flags & 2 == 0
                || destination.mask == 0
                || destination.kind != OperandKind::Register))
    {
        return fail(inst, b"invalid EVEX destination mask");
    }
    let mut broadcast = 0;
    for (i, operand) in inst.operands.iter().enumerate() {
        if i != 0 && (operand.mask != 0 || operand.zero) {
            return fail(inst, b"write mask is only valid on the destination");
        }
        if operand.broadcast != 0 {
            let layout = form.form.layout;
            let by = (inst.operands.last()).is_some_and(|it| it.kind == OperandKind::Immediate);
            let control = matches!(layout, L::NdsImm | L::UnaryImm | L::CompareMask | L::Shift);
            if broadcast != 0
                || layout == L::Shift && !by
                || form.flags & 4 == 0
                || operand.kind != OperandKind::Memory
                || i + 1 + usize::from(control) != inst.operands.len()
            {
                return fail(inst, b"invalid EVEX memory broadcast");
            }
            broadcast = operand.broadcast;
            form.form.memory_bits = u16::from(form.element_bits);
        }
    }
    let widens = form.form.layout == L::Widen;
    if broadcast != 0 && widens {
        // (It reads one element, however wide the result is.)
        form.form.layout = L::Unary;
    }
    let mut plan = prepare_vector_encoding(inst, &form.form, 32)?;
    // The vector width comes from the source for a mask result.
    let whole = if widens { plan.bits / 2 } else { plan.bits };
    if broadcast != 0 && whole / u32::from(form.element_bits) != u32::from(broadcast) {
        return fail(inst, b"EVEX broadcast count disagrees with vector width");
    }
    if form.form.layout == L::Shift && !plan.has_immediate {
        plan.memory_bits = 128;
    }
    if matches!(form.form.layout, L::Compress | L::Expand) {
        plan.memory_bits = u32::from(form.element_bits);
    }
    emit(
        out,
        &form,
        &plan,
        destination.mask,
        destination.zero,
        broadcast != 0,
    )?;
    Ok(true)
}
