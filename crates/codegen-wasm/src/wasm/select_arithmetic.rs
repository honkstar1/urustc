use super::{
    lowir_instruction_h::{Instruction, Literal, Value, convert_source_type},
    lowir_types_h::{
        BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, TypeKind, UnaryOp, ValueKind,
        integer_bits, is_unsigned, storage_bytes,
    },
    wasm_mir_h::{Error, Op, ValueType, WasmError, value_type},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn integer_view(&mut self, ty: Type, signed_view: bool) -> Result<(), Error> {
        let bits = integer_bits(ty.kind());
        if bits == 0 || bits >= 32 {
            return Ok(());
        }
        if !signed_view {
            self.out_.emit(Op::I32Const, &[(1u64 << bits) - 1])?;
            self.out_.emit(Op::I32And, &[])?;
        } else if bits == 8 || bits == 16 {
            self.out_.emit(
                if bits == 8 {
                    Op::I32Extend8S
                } else {
                    Op::I32Extend16S
                },
                &[],
            )?;
        } else {
            self.out_.emit(Op::I32Const, &[(32 - bits).into()])?;
            self.out_.emit(Op::I32Shl, &[])?;
            self.out_.emit(Op::I32Const, &[(32 - bits).into()])?;
            self.out_.emit(Op::I32ShrS, &[])?;
        }
        Ok(())
    }

    fn in_view(&self, operand: Value, ty: Type, signed_view: bool) -> bool {
        use super::lowir_instruction_h::kNoId;
        if !operand.is(ValueKind::Temp) || self.wide_locals_[operand.index as usize] != kNoId {
            return false;
        }
        let temp = &self.body_.temps[operand.index as usize];
        let bits = integer_bits(temp.r#type.kind());
        if bits >= 32 || bits != integer_bits(ty.kind()) || temp.def == kNoId {
            return false;
        }
        match self.body_.instructions[temp.def as usize].op {
            Opcode::Const
            | Opcode::Copy
            | Opcode::Load
            | Opcode::Unary
            | Opcode::Binary
            | Opcode::Convert
            | Opcode::Select => {
                if temp.r#type.kind() == TypeKind::I1 {
                    !signed_view
                } else {
                    is_unsigned(temp.r#type.kind()) != signed_view
                }
            }
            _ => false,
        }
    }

    pub(super) fn viewed(
        &mut self,
        operand: Value,
        ty: Type,
        signed_view: bool,
    ) -> Result<(), Error> {
        let bits = integer_bits(ty.kind());
        if operand.is(ValueKind::Integer) && bits != 0 && bits < 32 {
            let mask = (1u64 << bits) - 1;
            let mut low = self.body_.literals[operand.index as usize].low & mask;
            if signed_view && low >> (bits - 1) != 0 {
                low |= !mask;
            }
            self.out_.emit(Op::I32Const, &[low as i32 as i64 as u64])?;
            return Ok(());
        }
        self.value(operand, ty)?;
        if !self.in_view(operand, ty, signed_view) {
            self.integer_view(ty, signed_view)?;
        }
        Ok(())
    }

    /// The value that the two shifts below the `or` `inst` rotate to the
    /// left together, and how far.
    fn rotation(&self, inst: &Instruction) -> Option<(Value, u64)> {
        let bits = match inst.r#type.kind() {
            TypeKind::I32 | TypeKind::U32 => 32,
            TypeKind::I64 => 64,
            _ => return None,
        };
        let shift = |operand: Value| {
            if !operand.is(ValueKind::Temp) || operand.index < self.body_.parameter_count {
                return None;
            }
            let at = self.body_.temps[operand.index as usize].def as usize;
            let def = self.body_.instructions.get(at)?;
            let by = def.ops[1];
            // A slot may have another value by now.
            let kept = !def.ops[0].is(ValueKind::Slot);
            (def.op == Opcode::Binary && by.is(ValueKind::Integer) && kept).then(|| {
                let count = self.body_.literals[by.index as usize].low;
                (BinaryOp(def.sub), def.ops[0], count)
            })
        };
        let (first, second) = (shift(inst.ops[0])?, shift(inst.ops[1])?);
        let (left, right) = if first.0 == BinaryOp::Shl {
            (first, second)
        } else {
            (second, first)
        };
        (left.0 == BinaryOp::Shl
            && right.0 == BinaryOp::UShr
            && left.1 == right.1
            && left.2 < bits
            && left.2 + right.2 == bits)
            .then_some((left.1, left.2))
    }

    pub(super) fn binary(&mut self, inst: &Instruction) -> Result<(), Error> {
        if self.narrow(Value::temp(inst.result)) {
            return self.narrow_binary(inst);
        }
        let operation = BinaryOp(inst.sub);
        let ty = value_type(inst.r#type)?;
        let unsigned_view = matches!(operation, BinaryOp::UDiv | BinaryOp::UMod | BinaryOp::UShr);
        if operation == BinaryOp::Or
            && let Some((value, count)) = self.rotation(inst)
        {
            self.value(value, inst.r#type)?;
            self.constant(
                Literal {
                    low: count,
                    high: 0,
                },
                inst.r#type,
            )?;
            let op = if ty == ValueType::I64 {
                Op::I64Rotl
            } else {
                Op::I32Rotl
            };
            return Ok(self.out_.emit(op, &[])?);
        }
        let reads_view = !inst.r#type.is_float()
            && (unsigned_view
                || matches!(operation, BinaryOp::Div | BinaryOp::Mod | BinaryOp::Shr));
        if reads_view {
            self.viewed(inst.ops[0], inst.r#type, !unsigned_view)?;
            self.viewed(inst.ops[1], inst.r#type, !unsigned_view)?;
        } else {
            self.value(inst.ops[0], inst.r#type)?;
            if operation == BinaryOp::Shl {
                self.viewed(inst.ops[1], inst.r#type, true)?;
            } else {
                self.value(inst.ops[1], inst.r#type)?;
            }
        }
        if matches!(ty, ValueType::F32 | ValueType::F64) {
            let offset = match operation {
                BinaryOp::Add => 0,
                BinaryOp::Sub => 1,
                BinaryOp::Mul => 2,
                BinaryOp::Div => 3,
                _ => {
                    return Err(WasmError::from_literal(
                        b"unsupported Wasm floating binary operation",
                    )?
                    .into());
                }
            };
            self.out_.emit(
                Op(if ty == ValueType::F32 { 0x92 } else { 0xa0 } + offset),
                &[],
            )?;
            return Ok(());
        }
        let offset = match operation {
            BinaryOp::Add => 0,
            BinaryOp::Sub => 1,
            BinaryOp::Mul => 2,
            BinaryOp::Div => 3,
            BinaryOp::UDiv => 4,
            BinaryOp::Mod => 5,
            BinaryOp::UMod => 6,
            BinaryOp::And => 7,
            BinaryOp::Or => 8,
            BinaryOp::Xor => 9,
            BinaryOp::Shl => 10,
            BinaryOp::Shr => 11,
            BinaryOp::UShr => 12,
            _ => {
                return Err(
                    WasmError::from_literal(b"invalid Wasm integer binary operation")?.into(),
                );
            }
        };
        self.out_.emit(
            Op(if ty == ValueType::I64 { 0x7c } else { 0x6a } + offset),
            &[],
        )?;
        Ok(())
    }

    pub(super) fn unary(&mut self, inst: &Instruction) -> Result<(), Error> {
        let operation = UnaryOp(inst.sub);
        let ty = value_type(inst.r#type)?;
        let wide = ty == ValueType::I64;
        let floating = matches!(ty, ValueType::F32 | ValueType::F64);
        if operation == UnaryOp::Neg && !floating {
            self.constant(Literal { low: 0, high: 0 }, inst.r#type)?;
        }
        self.value(inst.ops[0], inst.r#type)?;
        match operation {
            UnaryOp::Neg => {
                let op = if floating {
                    if ty == ValueType::F32 {
                        Op::F32Neg
                    } else {
                        Op::F64Neg
                    }
                } else if wide {
                    Op::I64Sub
                } else {
                    Op::I32Sub
                };
                self.out_.emit(op, &[])?;
            }
            UnaryOp::Not => {
                self.out_
                    .emit(if wide { Op::I64Eqz } else { Op::I32Eqz }, &[])?;
                if wide {
                    self.out_.emit(Op::I64ExtendI32U, &[])?;
                }
            }
            UnaryOp::BitNot => {
                self.constant(
                    Literal {
                        low: u64::MAX,
                        high: u64::MAX,
                    },
                    inst.r#type,
                )?;
                self.out_
                    .emit(if wide { Op::I64Xor } else { Op::I32Xor }, &[])?;
            }
            UnaryOp::CountLeadingZeros | UnaryOp::Lzcnt => self
                .out_
                .emit(if wide { Op::I64Clz } else { Op::I32Clz }, &[])?,
            UnaryOp::CountTrailingZeros | UnaryOp::Tzcnt => self
                .out_
                .emit(if wide { Op::I64Ctz } else { Op::I32Ctz }, &[])?,
            UnaryOp::CountOnes => self
                .out_
                .emit(if wide { Op::I64Popcnt } else { Op::I32Popcnt }, &[])?,
            UnaryOp::IsConstant => {
                self.out_.emit(Op::Drop, &[])?;
                self.constant(
                    Literal {
                        low: u64::from(inst.ops[0].is(ValueKind::Integer)),
                        high: 0,
                    },
                    inst.r#type,
                )?;
            }
            UnaryOp::Floor | UnaryOp::Ceil | UnaryOp::Truncate | UnaryOp::Nearest => {
                let [narrow, wide] = match UnaryOp(inst.sub) {
                    UnaryOp::Floor => [Op::F32Floor, Op::F64Floor],
                    UnaryOp::Ceil => [Op::F32Ceil, Op::F64Ceil],
                    UnaryOp::Truncate => [Op::F32Trunc, Op::F64Trunc],
                    _ => [Op::F32Nearest, Op::F64Nearest],
                };
                let op = if ty == ValueType::F32 { narrow } else { wide };
                self.out_.emit(op, &[])?;
            }
            UnaryOp::Sqrt => self.out_.emit(
                if ty == ValueType::F32 {
                    Op::F32Sqrt
                } else {
                    Op::F64Sqrt
                },
                &[],
            )?,
            UnaryOp::ByteSwap => self.emit_byte_swap(inst, wide)?,
            _ => {}
        }
        Ok(())
    }

    fn emit_byte_swap(&mut self, inst: &Instruction, wide: bool) -> Result<(), Error> {
        let bytes = storage_bytes(inst.r#type) as u32;
        match bytes {
            1 => {}
            2 => {
                let tmp = self.add_local(ValueType::I32)?;
                self.out_.emit(Op::LocalTee, &[tmp.into()])?;
                self.out_.emit(Op::I32Const, &[8])?;
                self.out_.emit(Op::I32ShrU, &[])?;
                self.out_.emit(Op::I32Const, &[0xff])?;
                self.out_.emit(Op::I32And, &[])?;
                self.out_.emit(Op::LocalGet, &[tmp.into()])?;
                self.out_.emit(Op::I32Const, &[0xff])?;
                self.out_.emit(Op::I32And, &[])?;
                self.out_.emit(Op::I32Const, &[8])?;
                self.out_.emit(Op::I32Shl, &[])?;
                self.out_.emit(Op::I32Or, &[])?;
            }
            4 => {
                let tmp = self.add_local(ValueType::I32)?;
                self.out_.emit(Op::LocalTee, &[tmp.into()])?;
                self.out_.emit(Op::I32Const, &[8])?;
                self.out_.emit(Op::I32Rotr, &[])?;
                self.out_
                    .emit(Op::I32Const, &[0xff00_ff00u32 as i32 as i64 as u64])?;
                self.out_.emit(Op::I32And, &[])?;
                self.out_.emit(Op::LocalGet, &[tmp.into()])?;
                self.out_.emit(Op::I32Const, &[8])?;
                self.out_.emit(Op::I32Rotl, &[])?;
                self.out_.emit(Op::I32Const, &[0x00ff_00ff])?;
                self.out_.emit(Op::I32And, &[])?;
                self.out_.emit(Op::I32Or, &[])?;
            }
            8 => {
                let tmp = self.add_local(ValueType::I64)?;
                self.out_.emit(Op::LocalTee, &[tmp.into()])?;
                self.out_.emit(Op::I64Const, &[0x00ff_00ff_00ff_00ff])?;
                self.out_.emit(Op::I64And, &[])?;
                self.out_.emit(Op::I64Const, &[8])?;
                self.out_.emit(Op::I64Shl, &[])?;
                self.out_.emit(Op::LocalGet, &[tmp.into()])?;
                self.out_.emit(Op::I64Const, &[8])?;
                self.out_.emit(Op::I64ShrU, &[])?;
                self.out_.emit(Op::I64Const, &[0x00ff_00ff_00ff_00ff])?;
                self.out_.emit(Op::I64And, &[])?;
                self.out_.emit(Op::I64Or, &[])?;
                self.out_.emit(Op::LocalTee, &[tmp.into()])?;
                self.out_.emit(Op::I64Const, &[0x0000_ffff_0000_ffff])?;
                self.out_.emit(Op::I64And, &[])?;
                self.out_.emit(Op::I64Const, &[16])?;
                self.out_.emit(Op::I64Shl, &[])?;
                self.out_.emit(Op::LocalGet, &[tmp.into()])?;
                self.out_.emit(Op::I64Const, &[16])?;
                self.out_.emit(Op::I64ShrU, &[])?;
                self.out_.emit(Op::I64Const, &[0x0000_ffff_0000_ffff])?;
                self.out_.emit(Op::I64And, &[])?;
                self.out_.emit(Op::I64Or, &[])?;
                self.out_.emit(Op::I64Const, &[32])?;
                self.out_.emit(Op::I64Rotr, &[])?;
            }
            _ => {
                self.out_.emit(Op::Drop, &[])?;
                for i in 0..bytes {
                    self.value(inst.ops[0], inst.r#type)?;
                    self.constant(
                        Literal {
                            low: (i * 8).into(),
                            high: 0,
                        },
                        inst.r#type,
                    )?;
                    self.out_
                        .emit(if wide { Op::I64ShrU } else { Op::I32ShrU }, &[])?;
                    self.constant(Literal { low: 255, high: 0 }, inst.r#type)?;
                    self.out_
                        .emit(if wide { Op::I64And } else { Op::I32And }, &[])?;
                    self.constant(
                        Literal {
                            low: ((bytes - 1 - i) * 8).into(),
                            high: 0,
                        },
                        inst.r#type,
                    )?;
                    self.out_
                        .emit(if wide { Op::I64Shl } else { Op::I32Shl }, &[])?;
                    if i != 0 {
                        self.out_
                            .emit(if wide { Op::I64Or } else { Op::I32Or }, &[])?;
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn compare(&mut self, inst: &Instruction) -> Result<(), Error> {
        let predicate = ComparePredicate(inst.sub);
        let (operands, predicate) = match inst.r#type.kind() {
            TypeKind::I64 => self.narrow_comparison(inst, predicate),
            _ => None,
        }
        .unwrap_or((inst.r#type, predicate));
        let ty = value_type(operands)?;
        let floating = matches!(ty, ValueType::F32 | ValueType::F64);
        let unordered = matches!(
            predicate,
            ComparePredicate::Ult
                | ComparePredicate::Ule
                | ComparePredicate::Ugt
                | ComparePredicate::Uge
        );
        if floating {
            self.value(inst.ops[0], operands)?;
            self.value(inst.ops[1], operands)?;
        } else {
            let mut signed_view = !unordered && operands.kind() != TypeKind::I1;
            if matches!(predicate, ComparePredicate::Eq | ComparePredicate::Ne)
                && (self.in_view(inst.ops[0], operands, false)
                    || self.in_view(inst.ops[1], operands, false))
            {
                signed_view = false;
            }
            self.viewed(inst.ops[0], operands, signed_view)?;
            self.viewed(inst.ops[1], operands, signed_view)?;
        }
        let offset = match predicate {
            ComparePredicate::Eq => 0,
            ComparePredicate::Ne => 1,
            ComparePredicate::Lt => 2,
            ComparePredicate::Ult => {
                if floating {
                    5
                } else {
                    3
                }
            }
            ComparePredicate::Gt => {
                if floating {
                    3
                } else {
                    4
                }
            }
            ComparePredicate::Ugt => {
                if floating {
                    4
                } else {
                    5
                }
            }
            ComparePredicate::Le => {
                if floating {
                    4
                } else {
                    6
                }
            }
            ComparePredicate::Ule => {
                if floating {
                    3
                } else {
                    7
                }
            }
            ComparePredicate::Ge => {
                if floating {
                    5
                } else {
                    8
                }
            }
            ComparePredicate::Uge => {
                if floating {
                    2
                } else {
                    9
                }
            }
            _ => return Err(WasmError::from_literal(b"invalid Wasm comparison")?.into()),
        };
        let first = match ty {
            ValueType::F32 => 0x5b,
            ValueType::F64 => 0x61,
            ValueType::I64 => 0x51,
            _ => 0x46,
        };
        self.out_.emit(Op(first + offset), &[])?;
        if floating && unordered {
            self.out_.emit(Op::I32Eqz, &[])?;
        }
        self.made_truth(inst)
    }

    pub(super) fn convert(&mut self, inst: &Instruction) -> Result<(), Error> {
        let operation = ConvertOp(inst.sub);
        let from = convert_source_type(inst);
        let source = value_type(from)?;
        let destination = value_type(inst.r#type)?;
        if operation == ConvertOp::Trunc
            && from.kind() == TypeKind::I64
            && destination == ValueType::I32
            && self.separate_half(inst.ops[0], false)?
        {
            return Ok(());
        }
        if matches!(operation, ConvertOp::SExt | ConvertOp::ZExt) {
            self.viewed(inst.ops[0], from, operation == ConvertOp::SExt)?;
            if self.narrow(Value::temp(inst.result)) {
                return Ok(());
            }
        } else {
            self.value(inst.ops[0], from)?;
        }
        if source == destination && !matches!(operation, ConvertOp::SExt | ConvertOp::ZExt) {
            return Ok(());
        }
        match operation {
            ConvertOp::SExt | ConvertOp::ZExt => {
                if destination == ValueType::I64 && source == ValueType::I32 {
                    self.out_.emit(
                        if operation == ConvertOp::SExt {
                            Op::I64ExtendI32S
                        } else {
                            Op::I64ExtendI32U
                        },
                        &[],
                    )?;
                }
            }
            ConvertOp::Trunc => {
                if source == ValueType::I64 && destination == ValueType::I32 {
                    self.out_.emit(Op::I32WrapI64, &[])?;
                }
            }
            ConvertOp::SIToFP | ConvertOp::UIToFP => {
                if !self.in_view(inst.ops[0], from, operation == ConvertOp::SIToFP) {
                    self.integer_view(from, operation == ConvertOp::SIToFP)?;
                }
                let first = if destination == ValueType::F32 {
                    0xb2
                } else {
                    0xb7
                };
                let offset = if source == ValueType::I64 { 2 } else { 0 }
                    + u16::from(operation == ConvertOp::UIToFP);
                self.out_.emit(Op(first + offset), &[])?;
            }
            ConvertOp::FPToSI | ConvertOp::FPToUI => {
                let offset = if destination == ValueType::I64 { 4 } else { 0 }
                    + if source == ValueType::F64 { 2 } else { 0 }
                    + u16::from(operation == ConvertOp::FPToUI);
                self.out_.emit(Op(0xfc00 + offset), &[])?;
            }
            ConvertOp::FPExt => self.out_.emit(Op::F64PromoteF32, &[])?,
            ConvertOp::FPTrunc => self.out_.emit(Op::F32DemoteF64, &[])?,
            _ => {}
        }
        Ok(())
    }
}
