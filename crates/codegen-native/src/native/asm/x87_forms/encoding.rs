//! The instructions of the x87 unit: its stack of registers, numbers in
//! memory, and its state.

use super::asm_model_h::{Dialect, RegisterBank};
use super::assembler_h::Assembler;
use super::assembly_parser_h::{Instruction, Operand, OperandKind};
use super::emitter_cpp::Error;
use super::native_asm_operands_h::{fail, rm};

/// The opcode and the ModRM digit for a number in memory, by its width: 32,
/// 64 and 80 bits of a real number, 16, 32 and 64 of an integer. Opcode 0
/// stands for a width that the instruction doesn't have.
type Widths = [(u8, u8); 3];

/// How an instruction takes its operands. A register of the stack is added to
/// the opcode that stands for `st(0)`.
#[derive(Clone, Copy)]
enum Takes {
    Nothing(u16),
    /// The state in memory: opcode and digit.
    State(u8, u8),
    /// The control word in memory, by its digit.
    Control(u8),
    /// The status word in memory or `ax`.
    Status,
    /// A decimal number of 80 bits in memory, by its digit.
    Decimal(u8),
    /// A register of the stack.
    Register(u16),
    /// The same, `st(1)` if none is written.
    Other(u16),
    /// `st(0)`, which may be left out, and a register of the stack.
    Compare(u16),
    /// `st(0)` and a register of the stack.
    Move(u16),
    /// A register of the stack or a real number in memory.
    Transfer(u16, Widths),
    /// The same as an operand of `st(0)`, by the digit.
    Arithmetic(u8),
    /// A register of the stack and `st(0)`, which is popped.
    Pop(u8),
    Integer(Widths),
}

/// An operation on `st(0)` and an integer in memory.
const fn with_integer(digit: u8) -> Takes {
    Takes::Integer([(0xde, digit), (0xda, digit), (0, 0)])
}

fn takes(name: &[u8]) -> Option<Takes> {
    use Takes::*;
    Some(match name {
        b"fnop" => Nothing(0xd9d0),
        b"fchs" => Nothing(0xd9e0),
        b"fabs" => Nothing(0xd9e1),
        b"ftst" => Nothing(0xd9e4),
        b"fxam" => Nothing(0xd9e5),
        b"fld1" => Nothing(0xd9e8),
        b"fldl2t" => Nothing(0xd9e9),
        b"fldl2e" => Nothing(0xd9ea),
        b"fldpi" => Nothing(0xd9eb),
        b"fldlg2" => Nothing(0xd9ec),
        b"fldln2" => Nothing(0xd9ed),
        b"fldz" => Nothing(0xd9ee),
        b"f2xm1" => Nothing(0xd9f0),
        b"fyl2x" => Nothing(0xd9f1),
        b"fptan" => Nothing(0xd9f2),
        b"fpatan" => Nothing(0xd9f3),
        b"fxtract" => Nothing(0xd9f4),
        b"fprem1" => Nothing(0xd9f5),
        b"fdecstp" => Nothing(0xd9f6),
        b"fincstp" => Nothing(0xd9f7),
        b"fprem" => Nothing(0xd9f8),
        b"fyl2xp1" => Nothing(0xd9f9),
        b"fsqrt" => Nothing(0xd9fa),
        b"fsincos" => Nothing(0xd9fb),
        b"frndint" => Nothing(0xd9fc),
        b"fscale" => Nothing(0xd9fd),
        b"fsin" => Nothing(0xd9fe),
        b"fcos" => Nothing(0xd9ff),
        b"fucompp" => Nothing(0xdae9),
        b"fnclex" | b"fclex" => Nothing(0xdbe2),
        b"fninit" | b"finit" => Nothing(0xdbe3),
        b"fcompp" => Nothing(0xded9),
        b"fldenv" => State(0xd9, 4),
        b"fnstenv" | b"fstenv" => State(0xd9, 6),
        b"frstor" => State(0xdd, 4),
        b"fnsave" | b"fsave" => State(0xdd, 6),
        b"fldcw" => Control(5),
        b"fnstcw" | b"fstcw" => Control(7),
        b"fnstsw" | b"fstsw" => Status,
        b"fbld" => Decimal(4),
        b"fbstp" => Decimal(6),
        b"ffree" => Register(0xddc0),
        b"fxch" => Other(0xd9c8),
        b"fucom" => Other(0xdde0),
        b"fucomp" => Other(0xdde8),
        b"fucomi" => Compare(0xdbe8),
        b"fcomi" => Compare(0xdbf0),
        b"fucomip" => Compare(0xdfe8),
        b"fcomip" => Compare(0xdff0),
        b"fcmovb" => Move(0xdac0),
        b"fcmove" => Move(0xdac8),
        b"fcmovbe" => Move(0xdad0),
        b"fcmovu" => Move(0xdad8),
        b"fcmovnb" => Move(0xdbc0),
        b"fcmovne" => Move(0xdbc8),
        b"fcmovnbe" => Move(0xdbd0),
        b"fcmovnu" => Move(0xdbd8),
        b"fld" => Transfer(0xd9c0, [(0xd9, 0), (0xdd, 0), (0xdb, 5)]),
        b"fst" => Transfer(0xddd0, [(0xd9, 2), (0xdd, 2), (0, 0)]),
        b"fstp" => Transfer(0xddd8, [(0xd9, 3), (0xdd, 3), (0xdb, 7)]),
        b"fadd" => Arithmetic(0),
        b"fmul" => Arithmetic(1),
        b"fcom" => Arithmetic(2),
        b"fcomp" => Arithmetic(3),
        b"fsub" => Arithmetic(4),
        b"fsubr" => Arithmetic(5),
        b"fdiv" => Arithmetic(6),
        b"fdivr" => Arithmetic(7),
        b"faddp" => Pop(0),
        b"fmulp" => Pop(1),
        b"fsubp" => Pop(4),
        b"fsubrp" => Pop(5),
        b"fdivp" => Pop(6),
        b"fdivrp" => Pop(7),
        b"fild" => Integer([(0xdf, 0), (0xdb, 0), (0xdf, 5)]),
        b"fisttp" => Integer([(0xdf, 1), (0xdb, 1), (0xdd, 1)]),
        b"fist" => Integer([(0xdf, 2), (0xdb, 2), (0, 0)]),
        b"fistp" => Integer([(0xdf, 3), (0xdb, 3), (0xdf, 7)]),
        b"fiadd" => with_integer(0),
        b"fimul" => with_integer(1),
        b"ficom" => with_integer(2),
        b"ficomp" => with_integer(3),
        b"fisub" => with_integer(4),
        b"fisubr" => with_integer(5),
        b"fidiv" => with_integer(6),
        b"fidivr" => with_integer(7),
        _ => return None,
    })
}

/// What the instruction `name` takes and the width that its suffix states,
/// or 0. In AT&T syntax `s`, `l` and `t` are 32, 64 and 80 bits of a real
/// number, and `s`, `l` and `ll` or `q` are 16, 32 and 64 of an integer.
fn select(name: &[u8]) -> Option<(Takes, u16)> {
    if let Some(form) = takes(name) {
        return Some((form, 0));
    }
    let (&suffix, stem) = name.split_last()?;
    // (`fmull` is `fmul` with one `l`.)
    let (form, suffix) = match (takes(stem), stem) {
        (Some(form), _) => (form, suffix),
        (None, [stem @ .., b'l']) if suffix == b'l' => (takes(stem)?, b'q'),
        _ => return None,
    };
    let bits = match (form, suffix) {
        (Takes::Transfer(..) | Takes::Arithmetic(_), b's') => 32,
        (Takes::Transfer(..) | Takes::Arithmetic(_), b'l') => 64,
        (Takes::Transfer(..), b't') => 80,
        (Takes::Integer(_), b's') => 16,
        (Takes::Integer(_), b'l') => 32,
        (Takes::Integer(_), b'q') => 64,
        _ => return None,
    };
    Some((form, bits))
}

/// The number of a register of the stack.
fn stack(operand: &Operand, inst: &Instruction) -> Result<u8, Error> {
    if operand.kind != OperandKind::Register || operand.reg.bank != RegisterBank::X87 {
        return fail(inst, b"x87 instruction requires a register of its stack");
    }
    Ok(operand.reg.number)
}

fn on_stack(out: &mut Assembler, opcode: u16, register: u8) -> Result<(), Error> {
    let [first, second] = opcode.to_be_bytes();
    out.byte(first)?;
    out.byte(second | register)?;
    Ok(())
}

fn in_memory(
    out: &mut Assembler,
    inst: &Instruction,
    (opcode, digit): (u8, u8),
) -> Result<(), Error> {
    let [place] = inst.operands.as_slice() else {
        return fail(inst, b"x87 instruction requires one operand");
    };
    if place.kind != OperandKind::Memory {
        return fail(inst, b"x87 instruction requires memory");
    }
    let opcode = (u32::from(opcode), 1);
    out.op(
        0,
        false,
        opcode,
        u32::from(digit),
        &rm(place, inst)?,
        (false, 0),
    )
}

/// A number in memory of the width that `suffix` or the operand states.
fn number(
    out: &mut Assembler,
    inst: &Instruction,
    suffix: u16,
    (bits, forms): ([u16; 3], Widths),
) -> Result<(), Error> {
    let stated = inst.operands.first().map_or(0, |place| place.bits);
    if suffix != 0 && stated != 0 && stated != suffix {
        return fail(inst, b"invalid x87 memory operand or width");
    }
    let width = if suffix != 0 { suffix } else { stated };
    match bits.iter().zip(forms).find(|(bits, _)| **bits == width) {
        Some((_, form)) if form.0 != 0 => in_memory(out, inst, form),
        _ => fail(inst, b"x87 instruction has no form of this memory width"),
    }
}

/// `digit` as an operation whose result goes to a register other than the
/// top: Intel's names of subtraction and division are AT&T's reversed ones.
fn into_other(inst: &Instruction, digit: u8) -> u8 {
    digit ^ u8::from(digit >= 4 && inst.dialect == Dialect::Intel)
}

/// `form`, a comparison or an arithmetic instruction of `st(0)`.
fn arithmetic(
    out: &mut Assembler,
    inst: &Instruction,
    digit: u8,
    suffix: u16,
) -> Result<(), Error> {
    let compares = matches!(digit, 2 | 3);
    let below = 0xc0 | u16::from(digit) << 3;
    match inst.operands.as_slice() {
        [place] if suffix != 0 || place.kind == OperandKind::Memory => {
            let forms = [(0xd8, digit), (0xdc, digit), (0, 0)];
            number(out, inst, suffix, (REAL, forms))
        }
        [] if compares => on_stack(out, 0xd800 | below, 1),
        // Without operands, it is the instruction that pops.
        [] => pop(out, inst, digit),
        [other] => on_stack(out, 0xd800 | below, stack(other, inst)?),
        [to, other] if !compares => match (stack(to, inst)?, stack(other, inst)?) {
            (0, other) => on_stack(out, 0xd800 | below, other),
            (to, 0) => {
                let digit = into_other(inst, digit);
                on_stack(out, 0xdcc0 | u16::from(digit) << 3, to)
            }
            _ => fail(inst, b"x87 arithmetic requires ST(0) as one operand"),
        },
        _ => fail(inst, b"incorrect x87 operand count"),
    }
}

fn pop(out: &mut Assembler, inst: &Instruction, digit: u8) -> Result<(), Error> {
    let to = match inst.operands.as_slice() {
        [] => 1,
        [to] => stack(to, inst)?,
        [to, top] if stack(top, inst)? == 0 => stack(to, inst)?,
        _ => {
            return fail(
                inst,
                b"x87 arithmetic that pops requires ST(0) as its source",
            );
        }
    };
    let digit = into_other(inst, digit);
    on_stack(out, 0xdec0 | u16::from(digit) << 3, to)
}

const REAL: [u16; 3] = [32, 64, 80];
const INTEGER: [u16; 3] = [16, 32, 64];

/// Whether the instruction `name` waits for pending exceptions first: those
/// that have a twin with an `n`. The wait is an instruction of its own, so it
/// stands before the prefixes of the one that follows.
pub fn waits(name: &[u8]) -> bool {
    matches!(
        name,
        b"finit" | b"fclex" | b"fstenv" | b"fsave" | b"fstcw" | b"fstsw"
    )
}

/// Encodes `inst` without its wait ([`waits`]) if it is an instruction of the
/// x87 unit.
pub fn encode_x87_form(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    let name = inst.mnemonic.as_bytes();
    let Some((form, suffix)) = select(name) else {
        return Ok(false);
    };
    if inst.prefix != 0 {
        return fail(inst, b"prefix is invalid for this instruction form");
    }
    let operands = inst.operands.as_slice();
    let width = operands.first().map_or(0, |operand| operand.bits);
    match (form, operands) {
        (Takes::Nothing(opcode), []) => on_stack(out, opcode, 0)?,
        (Takes::State(opcode, digit), _) => in_memory(out, inst, (opcode, digit))?,
        (Takes::Control(digit), _) if matches!(width, 0 | 16) => {
            in_memory(out, inst, (0xd9, digit))?;
        }
        (Takes::Status, []) => on_stack(out, 0xdfe0, 0)?,
        (Takes::Status, [word]) if word.kind == OperandKind::Register => {
            let reg = &word.reg;
            if reg.bank != RegisterBank::Gpr || reg.number != 0 || word.bits != 16 {
                return fail(inst, b"x87 status goes to AX or memory");
            }
            on_stack(out, 0xdfe0, 0)?;
        }
        (Takes::Status, _) if matches!(width, 0 | 16) => in_memory(out, inst, (0xdd, 7))?,
        (Takes::Decimal(digit), _) if matches!(width, 0 | 80) => {
            in_memory(out, inst, (0xdf, digit))?;
        }
        (Takes::Control(_) | Takes::Status | Takes::Decimal(_), _) => {
            return fail(inst, b"invalid x87 memory operand or width");
        }
        (Takes::Other(opcode) | Takes::Compare(opcode), []) => on_stack(out, opcode, 1)?,
        (Takes::Register(opcode) | Takes::Other(opcode) | Takes::Compare(opcode), [register]) => {
            on_stack(out, opcode, stack(register, inst)?)?
        }
        (Takes::Compare(opcode) | Takes::Move(opcode), [top, register])
            if stack(top, inst)? == 0 =>
        {
            on_stack(out, opcode, stack(register, inst)?)?;
        }
        (Takes::Transfer(opcode, _), [register])
            if suffix == 0 && register.kind == OperandKind::Register =>
        {
            on_stack(out, opcode, stack(register, inst)?)?;
        }
        (Takes::Transfer(_, forms), _) => number(out, inst, suffix, (REAL, forms))?,
        (Takes::Integer(forms), _) => number(out, inst, suffix, (INTEGER, forms))?,
        (Takes::Arithmetic(digit), _) => arithmetic(out, inst, digit, suffix)?,
        (Takes::Pop(digit), _) => pop(out, inst, digit)?,
        _ => return fail(inst, b"incorrect x87 operands"),
    }
    Ok(true)
}
