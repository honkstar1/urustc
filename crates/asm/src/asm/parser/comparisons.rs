//! `cmpltps` and its kind: a comparison whose name says what `cmpps` takes
//! as a number.

use super::super::assembly_parser_h::{Instruction, Operand, OperandKind};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::vector;

/// The comparisons in the order of their numbers. SSE knows the first eight.
const NAMES: [&[u8]; 32] = [
    b"eq",
    b"lt",
    b"le",
    b"unord",
    b"neq",
    b"nlt",
    b"nle",
    b"ord",
    b"eq_uq",
    b"nge",
    b"ngt",
    b"false",
    b"neq_oq",
    b"ge",
    b"gt",
    b"true",
    b"eq_os",
    b"lt_oq",
    b"le_oq",
    b"unord_s",
    b"neq_us",
    b"nlt_uq",
    b"nle_uq",
    b"ord_s",
    b"eq_us",
    b"nge_uq",
    b"ngt_uq",
    b"false_os",
    b"neq_os",
    b"ge_oq",
    b"gt_oq",
    b"true_us",
];

/// Turns the comparison in the name of `inst`, whose operands are in the
/// order of Intel, into its last operand.
pub fn number(inst: &mut Instruction) -> Result<(), StringError> {
    let name = inst.mnemonic.as_bytes();
    let (stem, known) = match name {
        [b'v', b'c', b'm', b'p', ..] | [b'v', b'p', b'c', b'm', b'p', ..] => (4, NAMES.len()),
        [b'c', b'm', b'p', ..] => (3, 8),
        _ => return Ok(()),
    };
    if let Some(rest) = name.strip_prefix(b"vpcmp") {
        return integers(inst, rest.len());
    }
    let Some(end) = name.len().checked_sub(2).filter(|&end| end > stem) else {
        return Ok(());
    };
    let kind = &name[end..];
    let Some(number) = NAMES[..known].iter().position(|n| *n == &name[stem..end]) else {
        return Ok(());
    };
    if !matches!(kind, b"ps" | b"pd" | b"ss" | b"sd") {
        return Ok(());
    }
    let whole = ByteString::concat(&name[..stem], kind)?;
    rename(inst, whole, number)
}

/// `vpcmpltud` and its kind, which compare integers for a mask. (`vpcmpeqd` is
/// an instruction of its own, and so is `vpcmpgtd`.)
fn integers(inst: &mut Instruction, rest: usize) -> Result<(), StringError> {
    let name = inst.mnemonic.as_bytes();
    let (stem, rest) = name.split_at(name.len() - rest);
    let unsigned = matches!(rest, [.., b'u', b'b' | b'w' | b'd' | b'q']);
    let signed = matches!(rest, [.., b'b' | b'w' | b'd' | b'q']);
    if !signed {
        return Ok(());
    }
    let (kind, suffix) = rest.split_at(rest.len() - 1 - usize::from(unsigned));
    let Some(number) = NAMES[..7].iter().position(|n| *n == kind) else {
        return Ok(());
    };
    if kind == b"unord" || (number == 0 && !unsigned) {
        return Ok(());
    }
    let whole = ByteString::concat(stem, suffix)?;
    rename(inst, whole, number)
}

fn rename(inst: &mut Instruction, name: ByteString, number: usize) -> Result<(), StringError> {
    inst.mnemonic = name;
    let mut control = Operand::default();
    control.kind = OperandKind::Immediate;
    control.immediate = number as u64;
    Ok(vector::push(&mut inst.operands, control)?)
}
