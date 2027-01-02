//! Calls of the intrinsics of `sema/instruction_table_avx512.rs`: the
//! operands are loaded into vector, mask and general registers, the row's
//! instruction runs, and its result is taken out again.

use super::ast_expressions_h::CallExpr;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, FunctionLowering, Place, RValue};
use super::function_records_h::FunctionEntity;
use super::instruction_table_avx512_h::Wide;
use super::lowir_instruction_h::Value;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_types_h::TypeKind;
use super::program_lowering_h::LoweringError;
use super::semantic_types_h::TypeKind as SemanticKind;
use super::target_model_h::is_msvc;
use crate::compat::node::{Must as _, Node};
use crate::compat::{cpp_try, vector};
use std::fmt::Write as _;

/// The registers an argument may arrive in, by the letters of
/// `Sequence::inputs`, with their 32-bit and 64-bit names. `a` holds the
/// result or its address.
const ARGUMENTS: [(u8, &str, &str); 6] = [
    (b'c', "%ecx", "%rcx"),
    (b'd', "%edx", "%rdx"),
    (b'8', "%r8d", "%r8"),
    (b'9', "%r9d", "%r9"),
    (b'0', "%r10d", "%r10"),
    (b'1', "%r11d", "%r11"),
];

const CLOBBERS: [&str; 11] = [
    "xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "k0", "k1", "k2", "k3", "memory",
];

/// The rounding argument that asks for the direction in `mxcsr`.
const CURRENT_DIRECTION: u64 = 4;

/// Where an argument's value is while the instruction runs.
enum Operand {
    Vector { number: usize, bytes: u32 },
    Mask(usize),
    General(&'static str),
    Immediate(u64),
}

/// The register a signature's letter names, by its bytes; 0 for a scalar.
fn vector_bytes(letter: u8) -> u32 {
    match letter {
        b'A' | b'H' | b'W' | b'R' | b'F' | b'D' | b'V' | b'Y' => 16,
        b'B' | b'C' | b'I' | b'J' | b'X' | b'S' | b'G' | b'E' => 32,
        b'K' | b'L' | b'M' | b'N' | b'O' | b'Q' | b'T' | b'U' => 64,
        _ => 0,
    }
}

fn vector_register(number: usize, bytes: u32) -> String {
    let bank = match bytes {
        64 => 'z',
        32 => 'y',
        _ => 'x',
    };
    format!("%{bank}mm{number}")
}

/// The move of a vector or floating value between memory and a register.
fn vector_move(letter: u8) -> &'static str {
    match letter {
        b'f' => "vmovss",
        b'd' => "vmovsd",
        _ if vector_bytes(letter) == 64 => "vmovdqu64",
        _ => "vmovdqu",
    }
}

/// The move between a mask register and a general one, and whether the latter
/// is 64 bits wide.
fn mask_move(letter: u8) -> (&'static str, bool) {
    match letter {
        b'u' => ("kmovd", false),
        b'q' => ("kmovq", true),
        _ => ("kmovw", false),
    }
}

/// The instruction of a row, with its registers.
struct Text<'r> {
    row: &'r Wide,
    operands: Vec<Operand>,
    /// The vector registers the arguments take.
    vectors: usize,
    /// The result's register, once the text names it.
    result: Option<(String, bool)>,
}

impl Text<'_> {
    /// Replaces what stands between braces; `None` if the row is wrong.
    fn placeholder(&mut self, name: &str, out: &mut String) -> Option<()> {
        let returned = self.row.signature.as_bytes()[0];
        if name == "z" {
            out.push_str("{z}");
        } else if let Some(mask) = name.strip_prefix('k') {
            let Operand::Mask(number) = *self.operands.get(mask.parse::<usize>().ok()?)? else {
                return None;
            };
            write!(out, "{{%k{number}}}").ok()?;
        } else if let Some(result) = name.strip_prefix('=') {
            let (register, is_mask) = match result.parse::<usize>() {
                Ok(argument) => match *self.operands.get(argument)? {
                    Operand::Vector { number, bytes } => (vector_register(number, bytes), false),
                    _ => return None,
                },
                Err(_) if vector_bytes(returned) != 0 => {
                    (vector_register(self.vectors, vector_bytes(returned)), false)
                }
                Err(_) if matches!(returned, b'f' | b'd') => {
                    (vector_register(self.vectors, 16), false)
                }
                Err(_) if result == "k" || (result.is_empty() && b"bwuq".contains(&returned)) => {
                    ("%k0".to_owned(), true)
                }
                Err(_) if matches!(returned, b'q' | b'l') => ("%rax".to_owned(), false),
                Err(_) => ("%eax".to_owned(), false),
            };
            out.push_str(&register);
            self.result = Some((register, is_mask));
        } else {
            let digits = name.trim_end_matches(['g', 'y']);
            match *self.operands.get(digits.parse::<usize>().ok()?)? {
                Operand::Vector { number, bytes } => {
                    let bytes = if name.ends_with('y') { 32 } else { bytes };
                    out.push_str(&vector_register(number, bytes));
                }
                Operand::Mask(number) => write!(out, "%k{number}").ok()?,
                Operand::General(register) => out.push_str(register),
                Operand::Immediate(value) => write!(out, "{}", value & 255).ok()?,
            }
        }
        Some(())
    }

    /// Appends the row's instruction and the move of its result.
    fn instruction(&mut self, out: &mut String) -> Option<()> {
        let mut rest = self.row.text;
        while let Some((before, after)) = rest.split_once('{') {
            let (name, after) = after.split_once('}')?;
            out.push_str(before);
            self.placeholder(name, out)?;
            rest = after;
        }
        out.push_str(rest);
        let returned = self.row.signature.as_bytes()[0];
        if returned == b'v' {
            return Some(());
        }
        let (register, is_mask) = self.result.as_ref()?;
        if vector_bytes(returned) != 0 || matches!(returned, b'f' | b'd') {
            write!(out, "\n{} {register},(%rax)", vector_move(returned)).ok()?;
        } else if *is_mask {
            let (opcode, wide) = mask_move(returned);
            let general = if wide { "%rax" } else { "%eax" };
            write!(out, "\n{opcode} {register},{general}").ok()?;
        }
        Some(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    /// `__builtin_elementwise_fma`, with one rounding in each lane.
    #[inline(never)]
    pub(super) fn fused_multiply_add(
        &self,
        expr: Node<'u, CallExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let vector = facts.r#type.get().must().unqualified_type();
        let result_type = cpp_try!(self.lowering_.storage_type(vector));
        let bytes = cpp_try!(self.lowering_.size_of(vector, expr.base_.location));
        let lane = match vector.element_type() {
            Some(element) if vector.kind == SemanticKind::Vector => {
                cpp_try!(self.lowering_.size_of(element, expr.base_.location))
            }
            _ => 0,
        };
        let supported = is_msvc(self.program_.target());
        let (bank, load, lanes) = match (bytes, lane) {
            (16, 4) => ('x', "vmovdqu", "ps"),
            (32, 4) => ('y', "vmovdqu", "ps"),
            (64, 4) => ('z', "vmovdqu64", "ps"),
            (16, 8) => ('x', "vmovdqu", "pd"),
            (32, 8) => ('y', "vmovdqu", "pd"),
            (64, 8) => ('z', "vmovdqu64", "pd"),
            (4, 0) => ('x', "vmovss", "ss"),
            (8, 0) => ('x', "vmovsd", "sd"),
            _ => ('x', "", ""),
        };
        if !supported || lanes.is_empty() {
            return Err(cpp_try!(LoweringError::new(
                expr.base_.location,
                c"this fused multiply-add is not supported",
            ))
            .into());
        }
        let args = expr.get().arguments.as_nodes();
        let mut inputs: Vec<(u8, RValue)> = Vec::new();
        let mut text = String::new();
        for (i, argument) in args.iter().take(3).enumerate() {
            let (letter, _, register) = ARGUMENTS[i];
            let address = cpp_try!(self.vector_address(argument.must(), vector));
            cpp_try!(vector::push(&mut inputs, (letter, address)));
            let _ = writeln!(text, "{load} ({register}),%{bank}mm{i}");
        }
        let _ = write!(
            text,
            "vfmadd213{lanes} %{bank}mm2,%{bank}mm1,%{bank}mm0\n{load} %{bank}mm0,(%rax)"
        );
        let mut slot: Place = crate::compat::zeroed::zeroed();
        slot.storage = Value::slot(cpp_try!(self.generated_slot(SlotKind::Asm, result_type)));
        let address = RValue {
            value: cpp_try!(self.address_of(&slot)),
            r#type: self.program_.pointer_type(),
        };
        cpp_try!(vector::push(&mut inputs, (b'a', address)));
        cpp_try!(self.sequence_asm(expr, &text, &CLOBBERS, &inputs, None));
        self.load(result_type, &slot)
    }

    #[inline(never)]
    pub(super) fn wide(
        &self,
        expr: Node<'u, CallExpr>,
        function: &'u FunctionEntity,
        row: &'static Wide,
    ) -> Result<RValue, EmissionFailure> {
        let signature = function.base.r#type.get().must().canonical_type();
        let parameters = signature.param_list();
        let returned = signature.element_type().must();
        let args = expr.get().arguments.as_nodes();
        let letters = row.signature.as_bytes();
        if args.len() != parameters.len() || letters.len() != parameters.len() + 1 {
            return Err(cpp_try!(LoweringError::new(
                expr.base_.location,
                c"this intrinsic is declared with other parameters",
            ))
            .into());
        }
        let mut text = String::new();
        let mut inputs: Vec<(u8, RValue)> = Vec::new();
        let mut operands = Vec::new();
        let (mut vectors, mut masks) = (0, 0);
        for (i, &letter) in letters[1..].iter().enumerate() {
            let argument = args[i].must();
            if matches!(letter, b'n' | b'r') {
                let value = cpp_try!(self.constant_argument(argument));
                if letter == b'r' && value != CURRENT_DIRECTION {
                    return Err(cpp_try!(LoweringError::new(
                        argument.location,
                        c"this intrinsic only rounds in the current direction",
                    ))
                    .into());
                }
                cpp_try!(vector::push(&mut operands, Operand::Immediate(value)));
                continue;
            }
            let (register, narrow, full) = ARGUMENTS[inputs.len()];
            let bytes = vector_bytes(letter);
            // A mask is a general register's value where the row says so.
            let general = !b"bwuq".contains(&letter) || row.text.contains(&format!("{{{i}g}}"));
            let (operand, value) = if bytes != 0 || matches!(letter, b'f' | b'd') {
                let bytes = bytes.max(16);
                let number = vectors;
                vectors += 1;
                let value = cpp_try!(self.vector_address(argument, parameters[i]));
                let _ = writeln!(
                    text,
                    "{} ({full}),{}",
                    vector_move(letter),
                    vector_register(number, bytes)
                );
                (Operand::Vector { number, bytes }, value)
            } else {
                let value = cpp_try!(self.operand(argument, ConversionContext::Argument));
                if general {
                    let wide = matches!(letter, b'p' | b'P' | b'q' | b'l');
                    (Operand::General(if wide { full } else { narrow }), value)
                } else {
                    masks += 1;
                    let (opcode, wide) = mask_move(letter);
                    let source = if wide { full } else { narrow };
                    let _ = writeln!(text, "{opcode} {source},%k{masks}");
                    (Operand::Mask(masks), value)
                }
            };
            cpp_try!(vector::push(&mut inputs, (register, value)));
            cpp_try!(vector::push(&mut operands, operand));
        }
        let mut instruction = Text {
            row,
            operands,
            vectors,
            result: None,
        };
        if instruction.instruction(&mut text).is_none() {
            return Err(cpp_try!(LoweringError::new(
                expr.base_.location,
                c"this intrinsic cannot be assembled",
            ))
            .into());
        }
        let result_type = cpp_try!(self.lowering_.storage_type(returned));
        let mut slot: Place = crate::compat::zeroed::zeroed();
        let mut output = None;
        if result_type.kind() != TypeKind::Void {
            slot.storage = Value::slot(cpp_try!(self.generated_slot(SlotKind::Asm, result_type)));
            let address = cpp_try!(self.address_of(&slot));
            if vector_bytes(letters[0]) != 0 || matches!(letters[0], b'f' | b'd') {
                let address = RValue {
                    value: address,
                    r#type: self.program_.pointer_type(),
                };
                cpp_try!(vector::push(&mut inputs, (b'a', address)));
            } else {
                output = Some((b'a', result_type, address));
            }
        }
        cpp_try!(self.sequence_asm(expr, &text, &CLOBBERS, &inputs, output));
        if result_type.kind() == TypeKind::Void {
            return Ok(RValue {
                value: Value::none(),
                r#type: result_type,
            });
        }
        self.load(result_type, &slot)
    }
}
