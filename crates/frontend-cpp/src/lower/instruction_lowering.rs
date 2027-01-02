//! Calls of intrinsic functions that no definition of the unit provides: the
//! Microsoft environment's and Clang's `__builtin_ia32_` ones. Most are one
//! inline-assembly instruction sequence (sema/instruction_table.rs).

use super::assembly_packet_h::{GnuOperand, PacketInput, gnu_packet};
use super::ast_expressions_h::{CallExpr, Expr};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, FunctionLowering, Place, RValue};
use super::function_records_h::FunctionEntity;
use super::instruction_table_h::{Sequence, instruction_sequence, wide_instruction};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::Value;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_types_h::{Opcode, Type, TypeKind};
use super::program_lowering_h::LoweringError;
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticKind};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::{Architecture, Target, is_msvc};
use crate::compat::byte_string::ByteString;
use crate::compat::node::{Must as _, Node};
use crate::compat::{cpp_try, vector};

fn string_failure(_: crate::compat::byte_string::StringError) -> crate::compat::BadAlloc {
    crate::compat::BadAlloc
}

/// The intrinsics that are not a table row.
const SPECIAL: [&str; 7] = [
    "_AddressOfReturnAddress",
    "_ReturnAddress",
    "__assume",
    "__noop",
    "__va_start",
    "_alloca",
    "_mm_prefetch",
];

/// Register number plus one of a letter of `Sequence::inputs`.
fn register(letter: u8) -> u8 {
    1 + match letter {
        b'a' => 0,
        b'c' => 1,
        b'd' => 2,
        b'b' => 3,
        b'S' => 6,
        b'D' => 7,
        b'0' => 10,
        b'1' => 11,
        digit => digit - b'0',
    }
}

/// The name of `function` if it is an intrinsic that only a call can name:
/// no unit defines it and no library exports it (`_byteswap_` is the CRT's).
pub(super) fn call_only_intrinsic(function: &FunctionEntity, target: Target) -> Option<&str> {
    if !function.c_linkage.get() || function.defined.get() {
        return None;
    }
    let name = function.label.as_cstr()?.to_str().ok()?;
    if !name.starts_with('_') {
        return None;
    }
    let intrinsic = !name.starts_with("_byteswap_")
        && (instruction_sequence(name.as_bytes(), target).is_some()
            || wide_instruction(name.as_bytes(), target).is_some()
            || (is_msvc(target) && SPECIAL.contains(&name)));
    intrinsic.then_some(name)
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    /// The value of a direct call that is an intrinsic, or `None`.
    pub(super) fn intrinsic_sequence(
        &self,
        expr: Node<'u, CallExpr>,
    ) -> Result<Option<RValue>, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let Some(function) = facts.entity.get_as::<FunctionEntity>() else {
            return Ok(None);
        };
        let target = self.program_.target();
        if is_msvc(target)
            && let Some(value) =
                self.ms_exception_information(function, expr.get().base_.location)?
        {
            return Ok(Some(value));
        }
        if !function.c_linkage.get() || function.defined.get() {
            return Ok(None);
        }
        // Every intrinsic's name starts with an underscore.
        let Some(label) = function.label.as_cstr() else {
            return Ok(None);
        };
        if label.to_bytes().first() != Some(&b'_') {
            return Ok(None);
        }
        let Ok(name) = label.to_str() else {
            return Ok(None);
        };
        if is_msvc(target) && SPECIAL.contains(&name) {
            return self.special_intrinsic(expr, name).map(Some);
        }
        if is_msvc(target)
            && let Some(value) = self.native_intrinsic(expr, name)?
        {
            return Ok(Some(value));
        }
        if let Some(row) = instruction_sequence(name.as_bytes(), target) {
            return self.instruction(expr, function, row).map(Some);
        }
        match wide_instruction(name.as_bytes(), target) {
            Some(row) => self.wide(expr, function, row).map(Some),
            None => Ok(None),
        }
    }

    fn special_intrinsic(
        &self,
        expr: Node<'u, CallExpr>,
        name: &str,
    ) -> Result<RValue, EmissionFailure> {
        let args = expr.get().arguments.as_nodes();
        let pointer = self.program_.pointer_type();
        let none = RValue {
            value: Value::none(),
            r#type: Type::scalar(TypeKind::Void),
        };
        match name {
            // Neither evaluates its arguments.
            "__assume" => Ok(none),
            "__noop" => Ok(cpp_try!(self.integer(Type::scalar(TypeKind::I32), 0))),
            // The first argument is the list's address. The second only names
            // the last parameter.
            "__va_start" => {
                let list = cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
                let mut inst = make_instruction(Opcode::VaStart, Type::scalar(TypeKind::Void));
                inst.ops[0] = list.value;
                cpp_try!(self.emit(&inst));
                Ok(none)
            }
            "_alloca" => {
                let bytes = cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
                self.dynamic_stack_allocate(bytes, 16)
            }
            "_mm_prefetch" => {
                let hint = cpp_try!(self.constant_argument(args[1].must()));
                let text = match hint {
                    0 => "prefetchnta (%rcx)",
                    1 => "prefetcht0 (%rcx)",
                    2 => "prefetcht1 (%rcx)",
                    3 => "prefetcht2 (%rcx)",
                    _ => "prefetchw (%rcx)",
                };
                let address = cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
                cpp_try!(self.sequence_asm(expr, text, &[], &[(b'c', address)], None,));
                Ok(none)
            }
            _ => {
                let frame = make_instruction(Opcode::FrameAddress, pointer);
                let frame = cpp_try!(self.emit_value(frame, pointer));
                let offset = cpp_try!(self.integer(Type::scalar(TypeKind::I64), 1));
                let slot = cpp_try!(self.index(
                    pointer,
                    super::ir_symbol_model_h::IPK_NONE.0,
                    frame,
                    &offset,
                ));
                if name == "_AddressOfReturnAddress" {
                    return Ok(RValue {
                        value: slot.value,
                        r#type: pointer,
                    });
                }
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = slot.value;
                place.untyped = true;
                self.load(pointer, &place)
            }
        }
    }

    /// The integral constant an immediate operand requires.
    pub(super) fn constant_argument(&self, expr: Node<'u, Expr>) -> Result<u64, EmissionFailure> {
        let value = cpp_try!(self.operand(expr, ConversionContext::Argument));
        let mut bits = 0;
        if self.is_integer_literal(&value, &mut bits) {
            return Ok(bits);
        }
        Err(cpp_try!(LoweringError::new(
            expr.location,
            c"this intrinsic requires a constant argument",
        ))
        .into())
    }

    /// The address of a copy of a vector argument.
    pub(super) fn vector_address(
        &self,
        expr: Node<'u, Expr>,
        ty: &'u SemanticType,
    ) -> Result<RValue, EmissionFailure> {
        let storage = cpp_try!(self.lowering_.storage_type(ty));
        let value = cpp_try!(self.operand(expr, ConversionContext::Argument));
        let mut copy: Place = crate::compat::zeroed::zeroed();
        copy.storage = Value::slot(cpp_try!(self.generated_slot(SlotKind::Arg, storage)));
        cpp_try!(self.store(storage, &value, &copy));
        Ok(RValue {
            value: cpp_try!(self.address_of(&copy)),
            r#type: self.program_.pointer_type(),
        })
    }

    #[inline(never)]
    fn instruction(
        &self,
        expr: Node<'u, CallExpr>,
        function: &'u FunctionEntity,
        row: &'static Sequence,
    ) -> Result<RValue, EmissionFailure> {
        let signature = function.base.r#type.get().must().canonical_type();
        let parameters = signature.param_list();
        let returned = signature.element_type().must();
        let args = expr.get().arguments.as_nodes();
        let count = row.inputs.len().max(parameters.len());
        if args.len() != parameters.len()
            || (!row.signature.is_empty() && parameters.len() != count)
            || (row.signature.is_empty() && parameters.len() > row.inputs.len())
        {
            return Err(cpp_try!(LoweringError::new(
                expr.base_.location,
                c"this intrinsic is declared with other parameters",
            ))
            .into());
        }
        let mut immediate = 0;
        let mut inputs: Vec<(u8, RValue)> = Vec::new();
        for (i, &letter) in row.inputs.as_bytes().iter().take(args.len()).enumerate() {
            let argument = args[i].must();
            if letter == b'i' {
                immediate = cpp_try!(self.constant_argument(argument));
                continue;
            }
            let ty = parameters[i];
            let value = if ty.unqualified_type().kind == SemanticKind::Vector {
                cpp_try!(self.vector_address(argument, ty))
            } else {
                cpp_try!(self.operand(argument, ConversionContext::Argument))
            };
            cpp_try!(vector::push(&mut inputs, (letter, value)));
        }
        let result_type = cpp_try!(self.lowering_.storage_type(returned));
        let mut slot: Place = crate::compat::zeroed::zeroed();
        let mut output = None;
        let by_address = returned.unqualified_type().kind == SemanticKind::Vector;
        let void = result_type.kind() == TypeKind::Void;
        if !void {
            slot.storage = Value::slot(cpp_try!(self.generated_slot(SlotKind::Asm, result_type)));
            let address = cpp_try!(self.address_of(&slot));
            if by_address {
                let address = RValue {
                    value: address,
                    r#type: self.program_.pointer_type(),
                };
                cpp_try!(vector::push(
                    &mut inputs,
                    (row.output.as_bytes()[0], address)
                ));
            } else {
                output = Some((row.output.as_bytes()[0], result_type, address));
            }
        }
        let mut text = String::new();
        for (i, part) in row.text.split('#').enumerate() {
            if i != 0 {
                text.push_str(&immediate.to_string());
            }
            text.push_str(part);
        }
        let clobbers: Vec<&str> = row.clobbers.split(',').filter(|c| !c.is_empty()).collect();
        cpp_try!(self.sequence_asm(expr, &text, &clobbers, &inputs, output));
        if void {
            return Ok(RValue {
                value: Value::none(),
                r#type: result_type,
            });
        }
        self.load(result_type, &slot)
    }

    /// An `asm` statement with register operands, written in AT&T syntax with
    /// the registers named. `output` is its letter, type and address.
    pub(super) fn sequence_asm(
        &self,
        expr: Node<'u, CallExpr>,
        text: &str,
        clobbers: &[&str],
        inputs: &[(u8, RValue)],
        output: Option<(u8, Type, Value)>,
    ) -> Result<(), EmissionFailure> {
        let mut operands = Vec::new();
        let mut types = Vec::new();
        let mut values = Vec::new();
        if let Some((letter, ty, address)) = output {
            let mut operand = GnuOperand::default();
            cpp_try!(operand.constraint.append(b"=r").map_err(string_failure));
            operand.output = true;
            operand.bits = super::lowir_types_h::integer_bits(ty.kind());
            operand.fixed_register = register(letter);
            cpp_try!(vector::push(&mut operands, operand));
            cpp_try!(vector::push(&mut types, ty));
            cpp_try!(vector::push(&mut values, address));
        }
        for &(letter, value) in inputs {
            let mut operand = GnuOperand::default();
            cpp_try!(operand.constraint.append(b"r").map_err(string_failure));
            operand.bits = if value.r#type.kind() == TypeKind::Ptr {
                64
            } else {
                super::lowir_types_h::integer_bits(value.r#type.kind())
            };
            operand.fixed_register = register(letter);
            cpp_try!(vector::push(&mut operands, operand));
            cpp_try!(vector::push(&mut types, value.r#type));
            cpp_try!(vector::push(&mut values, value.value));
        }
        // The template language's own characters stand for themselves.
        let escaped = text
            .replace('%', "%%")
            .replace('{', "%{")
            .replace('}', "%}");
        let source = cpp_try!(ByteString::from_bytes(escaped.as_bytes()).map_err(string_failure));
        let mut names = Vec::new();
        for clobber in clobbers {
            let name = cpp_try!(ByteString::from_bytes(clobber.as_bytes()).map_err(string_failure));
            cpp_try!(vector::push(&mut names, name));
        }
        let location = expr.base_.location;
        let packet = gnu_packet(
            &source,
            &operands,
            &names,
            true,
            false,
            Architecture::X86_64,
        )
        .map_err(|_| LoweringError::new(location, c"this intrinsic cannot be assembled"));
        let packet = match packet {
            Ok(packet) => packet,
            Err(error) => return Err(cpp_try!(error).into()),
        };
        let input = PacketInput {
            definition: packet.definition,
            text: packet.text.as_bytes(),
            operands: &packet.operands,
            alternatives: &packet.alternatives,
            groups: &packet.groups,
            immediates: &packet.immediates,
            pieces: &packet.pieces,
            registers: &packet.registers,
            clobbers: &packet.clobbers,
        };
        let mut inst = make_instruction(Opcode::Asm, Type::scalar(TypeKind::Void));
        let location = cpp_try!(self.lowering_.debug_location(location));
        inst.immediate = self
            .program_
            .add_assembly(&input, &types, location)
            .map_err(SymbolFailure::from)? as i64;
        inst.extra_count = values.len() as u32;
        inst.extra_first = cpp_try!(self.builder_.add_operands(&values));
        cpp_try!(self.builder_.append(inst));
        Ok(())
    }
}
