//! The Microsoft intrinsics that LowIR has operations for. The other targets
//! that declare them, and the rest of them, keep the instruction table.

use super::ast_expressions_h::{CallExpr, Expr};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, FunctionLowering, Place, RValue};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::Value;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, MemoryOrder, Opcode, Type, TypeKind, UnaryOp,
    integer_bits,
};
use crate::compat::node::{Must as _, Node};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    /// The value of the call of `name`, or `None` if the table makes it.
    pub(super) fn native_intrinsic(
        &self,
        expr: Node<'u, CallExpr>,
        name: &str,
    ) -> Result<Option<RValue>, EmissionFailure> {
        let args = expr.get().arguments.as_nodes();
        let value = match name {
            "_byteswap_ushort" | "_byteswap_ulong" | "_byteswap_uint64" => {
                let value = self.argument(args[0].must())?;
                self.unary(UnaryOp::ByteSwap, &value)?
            }
            "_rotl" | "_lrotl" | "_rotl64" => self.rotate(args[0].must(), args[1].must(), true)?,
            "_rotr" | "_lrotr" | "_rotr64" => self.rotate(args[0].must(), args[1].must(), false)?,
            "__popcnt" | "__popcnt64" if self.lowering_.popcnt() => {
                let value = self.argument(args[0].must())?;
                self.unary(UnaryOp::CountOnes, &value)?
            }
            "_BitScanForward" | "_BitScanForward64" => {
                self.bit_scan(args[0].must(), args[1].must(), false)?
            }
            "_BitScanReverse" | "_BitScanReverse64" => {
                self.bit_scan(args[0].must(), args[1].must(), true)?
            }
            "_InterlockedIncrement16" | "_InterlockedIncrement" | "_InterlockedIncrement64" => {
                self.interlocked_add(args[0].must(), None, BinaryOp::Add)?
            }
            "_InterlockedDecrement16" | "_InterlockedDecrement" | "_InterlockedDecrement64" => {
                self.interlocked_add(args[0].must(), None, BinaryOp::Sub)?
            }
            "_InterlockedExchangeAdd8"
            | "_InterlockedExchangeAdd16"
            | "_InterlockedExchangeAdd"
            | "_InterlockedExchangeAdd64" => {
                self.interlocked_add(args[0].must(), Some(args[1].must()), BinaryOp::Add)?
            }
            "_InterlockedExchangeSub8"
            | "_InterlockedExchangeSub16"
            | "_InterlockedExchangeSub"
            | "_InterlockedExchangeSub64" => {
                self.interlocked_add(args[0].must(), Some(args[1].must()), BinaryOp::Sub)?
            }
            "_InterlockedExchange8"
            | "_InterlockedExchange16"
            | "_InterlockedExchange"
            | "_InterlockedExchange64"
            | "_InterlockedExchangePointer" => {
                let address = self.argument(args[0].must())?;
                let value = self.argument(args[1].must())?;
                let mut inst = make_instruction(Opcode::AtomicExchange, value.r#type);
                inst.ops[0] = address.value;
                inst.ops[1] = value.value;
                inst.order = MemoryOrder::SeqCst;
                RValue {
                    value: self.emit_value(inst, value.r#type)?,
                    r#type: value.r#type,
                }
            }
            "_InterlockedCompareExchange8"
            | "_InterlockedCompareExchange16"
            | "_InterlockedCompareExchange"
            | "_InterlockedCompareExchange64"
            | "_InterlockedCompareExchangePointer" => {
                self.interlocked_compare_exchange(args[0].must(), args[1].must(), args[2].must())?
            }
            _ => return Ok(None),
        };
        Ok(Some(value))
    }

    fn argument(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        self.operand(expr, ConversionContext::Argument)
    }

    /// `x << (n & w-1) | x >> (-n & w-1)`, which the backend makes a rotate.
    fn rotate(
        &self,
        x: Node<'u, Expr>,
        count: Node<'u, Expr>,
        left: bool,
    ) -> Result<RValue, EmissionFailure> {
        let x = self.argument(x)?;
        let mut count = self.argument(count)?;
        let ty = x.r#type;
        if count.r#type != ty {
            let (wide, narrow) = (integer_bits(ty.kind()), integer_bits(count.r#type.kind()));
            count = if wide > narrow {
                self.convert_op(ConvertOp::SExt, ty, &count)?
            } else if wide < narrow {
                self.convert_op(ConvertOp::Trunc, ty, &count)?
            } else {
                self.copy(ty, &count)?
            };
        }
        let mask = self.integer(ty, u64::from(integer_bits(ty.kind()) - 1))?;
        let zero = self.integer(ty, 0)?;
        let low = self.binary(BinaryOp::And, ty, &count, &mask, 0)?;
        let negated = self.binary(BinaryOp::Sub, ty, &zero, &count, 0)?;
        let high = self.binary(BinaryOp::And, ty, &negated, &mask, 0)?;
        let (up, down) = if left { (low, high) } else { (high, low) };
        let up = self.binary(BinaryOp::Shl, ty, &x, &up, 0)?;
        let down = self.binary(BinaryOp::UShr, ty, &x, &down, 0)?;
        self.binary(BinaryOp::Or, ty, &up, &down, 0)
    }

    /// The index of the lowest or highest set bit, stored only if there is one.
    fn bit_scan(
        &self,
        index: Node<'u, Expr>,
        mask: Node<'u, Expr>,
        reverse: bool,
    ) -> Result<RValue, EmissionFailure> {
        let index = self.argument(index)?;
        let mask = self.argument(mask)?;
        let ty = mask.r#type;
        let zero = self.integer(ty, 0)?;
        let found = self.new_block(BlockKind::IfThen)?;
        let done = self.new_block(BlockKind::IfEnd)?;
        let nonzero = self.compare(ComparePredicate::Ne, ty, &mask, &zero)?;
        self.branch(&nonzero, found, done)?;
        self.place(found)?;
        let mut position = if reverse {
            let above = self.unary(UnaryOp::CountLeadingZeros, &mask)?;
            let top = self.integer(ty, u64::from(integer_bits(ty.kind()) - 1))?;
            self.binary(BinaryOp::Xor, ty, &above, &top, 0)?
        } else {
            self.unary(UnaryOp::CountTrailingZeros, &mask)?
        };
        let narrow = Type::scalar(TypeKind::U32);
        if integer_bits(ty.kind()) == 64 {
            position = self.convert_op(ConvertOp::Trunc, narrow, &position)?;
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = index.value;
        place.untyped = true;
        self.store(narrow, &position, &place)?;
        self.jump(done)?;
        self.place(done)?;
        let nonzero = self.compare(ComparePredicate::Ne, ty, &mask, &zero)?;
        self.convert_op(ConvertOp::Trunc, Type::scalar(TypeKind::U8), &nonzero)
    }

    /// `op` is `Add` or `Sub`. With no operand the step is one and the result
    /// is the new value; with one the result is the old value.
    fn interlocked_add(
        &self,
        address: Node<'u, Expr>,
        operand: Option<Node<'u, Expr>>,
        op: BinaryOp,
    ) -> Result<RValue, EmissionFailure> {
        let address_value = self.argument(address)?;
        let (mut delta, ty) = match operand {
            Some(operand) => {
                let value = self.argument(operand)?;
                (value, value.r#type)
            }
            None => {
                let pointee = address
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .element_type();
                let ty = self
                    .lowering_
                    .storage_type(pointee.must().unqualified_type())?;
                (self.integer(ty, 1)?, ty)
            }
        };
        if op == BinaryOp::Sub {
            delta = self.unary(UnaryOp::Neg, &delta)?;
        }
        let mut inst = make_instruction(Opcode::AtomicAddFetch, ty);
        inst.ops[0] = address_value.value;
        inst.ops[1] = delta.value;
        inst.order = MemoryOrder::SeqCst;
        let updated = RValue {
            value: self.emit_value(inst, ty)?,
            r#type: ty,
        };
        if operand.is_none() {
            return Ok(updated);
        }
        self.binary(BinaryOp::Sub, ty, &updated, &delta, 0)
    }

    fn interlocked_compare_exchange(
        &self,
        address: Node<'u, Expr>,
        exchange: Node<'u, Expr>,
        comparand: Node<'u, Expr>,
    ) -> Result<RValue, EmissionFailure> {
        let address = self.argument(address)?;
        let exchange = self.argument(exchange)?;
        let comparand = self.argument(comparand)?;
        let ty = exchange.r#type;
        let mut expected: Place = crate::compat::zeroed::zeroed();
        expected.storage = Value::slot(self.generated_slot(SlotKind::AtomicExpected, ty)?);
        self.store(ty, &comparand, &expected)?;
        let mut inst = make_instruction(Opcode::AtomicCompareExchange, ty);
        inst.ops[0] = address.value;
        inst.ops[1] = self.address_of(&expected)?;
        inst.ops[2] = exchange.value;
        inst.order = MemoryOrder::SeqCst;
        inst.sub = MemoryOrder::SeqCst.0;
        self.emit_value(inst, Type::scalar(TypeKind::I64))?;
        self.load(ty, &expected)
    }
}
