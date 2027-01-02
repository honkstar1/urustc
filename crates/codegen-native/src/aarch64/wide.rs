use super::aarch64_error_h::AArch64Error;
use super::aarch64_integer_cpp::integer_condition;
use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::aarch64_words::{Word, WordPair};
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{Instruction, TempId, Value, convert_source_type, kNoId};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, TypeKind, UnaryOp, ValueKind, integer_bits,
};
use crate::compat::{BadAlloc, byte_string::ByteString};

/// The fields of the shift that fills a word with its sign.
const kSignWord: u32 = (63 << 16) | (63 << 10);

impl Selector<'_> {
    fn word(&mut self, reg: u32, word: Word) -> Result<(), Error> {
        match word {
            Word::Constant(bits) => Ok(self.constant(reg, bits)?),
            Word::Temp(temp) => self.value(reg, Value::temp(temp), Type::scalar(TypeKind::I64)),
        }
    }

    /// The register that holds `word`, if there is one.
    pub(super) fn word_register(&self, word: Word) -> Option<u32> {
        let Word::Temp(temp) = word else {
            return None;
        };
        let reg = self.registers_[temp as usize];
        (reg != kNoId && !self.rematerialized(temp)).then_some(reg)
    }

    /// Stores two words at the address in `base`.
    pub(super) fn store_words(&mut self, words: WordPair, base: u32) -> Result<(), Error> {
        let mut regs = [11, 15];
        for (reg, word) in regs.iter_mut().zip(words) {
            if word == Word::Constant(0) {
                *reg = 31;
            } else if let Some(held) = self.word_register(word) {
                *reg = held;
            } else {
                self.word(*reg, word)?;
            }
        }
        self.access(true, regs[0], base, 0, 8)?;
        self.access(true, regs[1], base, 8, 8)
    }

    pub(super) fn pair(&mut self, src: Value, lo: u32, hi: u32) -> Result<(), Error> {
        if let Some(words) = self.words_.of(src) {
            if self.word_register(words[1]) != Some(lo) {
                self.word(lo, words[0])?;
                return self.word(hi, words[1]);
            }
            // The high word is where the low word goes.
            if self.word_register(words[0]) == Some(hi) {
                self.r#move(9, hi)?;
                self.r#move(hi, lo)?;
                return Ok(self.r#move(lo, 9)?);
            }
            self.word(hi, words[1])?;
            return self.word(lo, words[0]);
        }
        if src.is(ValueKind::Integer) {
            let bits = self.body_.literals[src.index as usize];
            self.constant(lo, bits.low)?;
            self.constant(hi, bits.high)?;
            return Ok(());
        }
        self.address(16, src)?;
        if hi == 16 {
            self.access(false, lo, 16, 0, 8)?;
            self.access(false, hi, 16, 8, 8)?;
        } else {
            self.access(false, hi, 16, 8, 8)?;
            self.access(false, lo, 16, 0, 8)?;
        }
        Ok(())
    }

    pub(super) fn save_pair(&mut self, dest: TempId, lo: u32, hi: u32) -> Result<(), Error> {
        self.home_address(17, dest)?;
        self.access(true, lo, 17, 0, 8)?;
        self.access(true, hi, 17, 8, 8)?;
        Ok(())
    }

    /// Shifts the pair in x9 and x10 by a constant below 128.
    fn wide_shift_by(&mut self, op: BinaryOp, count: u32) -> Result<(), BadAlloc> {
        let left = op == BinaryOp::Shl;
        // Bits move from the near word to the far word.
        let (near, far) = if left { (9, 10) } else { (10, 9) };
        let shift = |this: &mut Self, dest, src, count: u32| {
            if count == 0 {
                this.r#move(dest, src)
            } else if left {
                let fields = ((64 - count) << 16) | ((63 - count) << 10);
                this.out_.emit(Op::Ubfm, dest, src, 0, fields)
            } else {
                let signed = op == BinaryOp::Shr;
                let op = if signed { Op::Sbfm } else { Op::Ubfm };
                this.out_.emit(op, dest, src, 0, (count << 16) | (63 << 10))
            }
        };
        if count >= 64 {
            shift(self, far, near, count - 64)?;
            return if op == BinaryOp::Shr {
                shift(self, near, near, 63)
            } else {
                self.constant(near, 0)
            };
        }
        if count != 0 {
            let low = if left { 64 - count } else { count };
            self.out_.emit(Op::Extr, far, 10, 9, low << 10)?;
        }
        shift(self, near, near, count)
    }

    fn wide_shift(&mut self, op: BinaryOp) -> Result<(), Error> {
        let left = op == BinaryOp::Shl;
        let (near, far) = if left { (9, 10) } else { (10, 9) };
        let logical = if left { Op::Lsl } else { Op::Lsr };
        let outer = if op == BinaryOp::Shr {
            Op::Asr
        } else {
            logical
        };
        // One bit plus ~count mod 64 keeps the cross bits zero at multiples of 64.
        self.constant(16, 1)?;
        self.out_
            .emit(if left { Op::Lsr } else { Op::Lsl }, 16, near, 16, 0)?;
        self.out_.emit(Op::Orn, 15, 31, 11, 0)?;
        self.out_
            .emit(if left { Op::Lsr } else { Op::Lsl }, 16, 16, 15, 0)?;
        self.out_.emit(logical, far, far, 11, 0)?;
        self.out_.emit(Op::Orr, far, far, 16, 0)?;
        self.out_.emit(outer, 16, near, 11, 0)?;
        self.constant(17, 64)?;
        self.out_.emit(Op::Subs, 31, 11, 17, 0)?;
        self.out_.emit(Op::Csel, far, far, 16, 3 << 12)?;
        if op == BinaryOp::Shr {
            self.constant(17, 63)?;
            self.out_.emit(Op::Asr, 17, near, 17, 0)?;
        }
        self.out_.emit(
            Op::Csel,
            near,
            16,
            if op == BinaryOp::Shr { 17 } else { 31 },
            3 << 12,
        )?;
        Ok(())
    }

    /// The registers that hold the words of `src`. A word without one goes to
    /// `scratch`.
    fn pair_registers(&mut self, src: Value, scratch: [u32; 2]) -> Result<[u32; 2], Error> {
        let words = if src.is(ValueKind::Integer) {
            let bits = self.body_.literals[src.index as usize];
            [bits.low, bits.high].map(Word::Constant)
        } else if let Some(words) = self.words_.of(src) {
            words
        } else if let Some(word) = self.words_.sign_extended(src) {
            let low = self.operand_register(word, Type::scalar(TypeKind::I64), scratch[0])?;
            self.out_.emit(Op::Sbfm, scratch[1], low, 0, kSignWord)?;
            return Ok([low, scratch[1]]);
        } else {
            self.pair(src, scratch[0], scratch[1])?;
            return Ok(scratch);
        };
        let mut regs = scratch;
        for (reg, word) in regs.iter_mut().zip(words) {
            if word == Word::Constant(0) {
                *reg = 31;
            } else if let Some(held) = self.word_register(word) {
                *reg = held;
            } else {
                self.word(*reg, word)?;
            }
        }
        Ok(regs)
    }

    /// For each half of `result` its own register, if it has one.
    fn result_registers(&self, result: TempId) -> [Option<u32>; 2] {
        self.words_.received(result).map_or([None; 2], |words| {
            words
                .map(|word| (word != kNoId).then(|| self.registers_[word as usize]))
                .map(|reg| reg.filter(|&reg| reg != kNoId))
        })
    }

    /// Puts the words in `regs` where the halves of `result` live. A register
    /// of `regs` is a scratch register or the one that its half lives in.
    fn save_words(&mut self, result: TempId, regs: [u32; 2]) -> Result<(), Error> {
        let Some(words) = self.words_.received(result) else {
            return self.save_pair(result, regs[0], regs[1]);
        };
        for (word, reg) in words.into_iter().zip(regs) {
            if word != kNoId && self.uses_[word as usize] != 0 {
                self.save(reg, word, true)?;
            }
        }
        Ok(())
    }

    /// Computes a pair from two pairs. The second instruction may need the
    /// flags of the first.
    fn wide_words(
        &mut self,
        inst: &Instruction,
        [a, b]: [Value; 2],
        ops: [Op; 2],
    ) -> Result<(), Error> {
        let left = match a.kind {
            ValueKind::None => [31; 2],
            _ => self.pair_registers(a, [9, 10])?,
        };
        let right = self.pair_registers(b, [11, 15])?;
        let own = self.result_registers(inst.result);
        // The high words are still to be read when the low word is written.
        let low = own[0].filter(|&reg| reg != left[1] && reg != right[1]);
        let regs = [low.unwrap_or(9), own[1].unwrap_or(10)];
        for half in 0..2 {
            self.out_
                .emit(ops[half], regs[half], left[half], right[half], 0)?;
        }
        self.save_words(inst.result, regs)
    }

    /// Compares two pairs and returns the condition that holds if `inst` does.
    pub(super) fn wide_compare(&mut self, inst: &Instruction) -> Result<u32, Error> {
        let predicate = ComparePredicate(inst.sub);
        let (mut a, mut b) = (inst.ops[0], inst.ops[1]);
        // A borrow out of both words says which is less, not which is greater.
        let condition = match predicate {
            ComparePredicate::Gt => integer_condition(ComparePredicate::Lt.0),
            ComparePredicate::Le => integer_condition(ComparePredicate::Ge.0),
            ComparePredicate::Ugt => integer_condition(ComparePredicate::Ult.0),
            ComparePredicate::Ule => integer_condition(ComparePredicate::Uge.0),
            _ => kNoId,
        };
        if condition != kNoId {
            std::mem::swap(&mut a, &mut b);
        }
        let left = self.pair_registers(a, [9, 10])?;
        let right = self.pair_registers(b, [11, 15])?;
        self.out_.emit(Op::Subs, 31, left[0], right[0], 0)?;
        if predicate == ComparePredicate::Eq || predicate == ComparePredicate::Ne {
            // Without equal low words the flags say "not equal" as they are.
            self.out_.emit(Op::Ccmp, 0, left[1], right[1], 0)?;
        } else {
            self.out_.emit(Op::Sbcs, 31, left[1], right[1], 0)?;
        }
        Ok(if condition == kNoId {
            integer_condition(inst.sub)
        } else {
            condition
        })
    }

    /// Whether `value` is a word that is extended with its sign.
    fn signed_factor(&self, value: Value) -> bool {
        if value.is(ValueKind::Integer) {
            let bits = self.body_.literals[value.index as usize];
            return bits.high == (bits.low as i64 >> 63) as u64;
        }
        self.words_.sign_extended(value).is_some()
    }

    /// The low word of a product comes from the low words of its factors. The
    /// high word is that of the same product, plus the products of each high
    /// word and the other low word. Widened words have nothing to add: their
    /// high words are zero, or `smulh` knows them.
    fn wide_product(&mut self, inst: &Instruction) -> Result<(), Error> {
        let [a, b] = [inst.ops[0], inst.ops[1]];
        let signed = self.signed_factor(a) && self.signed_factor(b);
        let mut factor = |value: Value, scratch: [u32; 2]| {
            if !signed {
                return self.pair_registers(value, scratch);
            }
            let word = self.words_.sign_extended(value).unwrap_or(value);
            let low = self.operand_register(word, Type::scalar(TypeKind::I64), scratch[0])?;
            Ok([low, 31])
        };
        let (left, right) = (factor(a, [9, 10])?, factor(b, [11, 15])?);
        let used = |reg: u32| left.contains(&reg) || right.contains(&reg);
        let read = match self.words_.received(inst.result) {
            Some(words) => words.map(|word| word != kNoId && self.uses_[word as usize] != 0),
            None => [true; 2],
        };
        let own = self.result_registers(inst.result);
        let free = own.map(|reg| reg.filter(|&reg| !used(reg)));
        let whole = left[1] == 31 && right[1] == 31;
        // What is written first must leave the factors alone.
        let low_first = read[0] && free[1].is_none() && free[0].is_some();
        let high = match (own[1], free[1]) {
            (_, Some(reg)) => reg,
            (Some(reg), None) if whole && (low_first || !read[0]) => reg,
            _ => 16,
        };
        let low = own[0].unwrap_or(9);
        if low_first {
            self.out_.emit(Op::Mul, low, left[0], right[0], 0)?;
        }
        if read[1] {
            let product = if signed { Op::Smulh } else { Op::Umulh };
            self.out_.emit(product, high, left[0], right[0], 0)?;
            for (word, other) in [(right[1], left[0]), (left[1], right[0])] {
                if word != 31 {
                    self.out_.emit(Op::Madd, high, other, word, high << 10)?;
                }
            }
        }
        if read[0] && !low_first {
            self.out_.emit(Op::Mul, low, left[0], right[0], 0)?;
        }
        self.save_words(inst.result, [low, high])
    }

    fn wide_binary(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = BinaryOp(inst.sub);
        let words = match op {
            BinaryOp::Add => Some([Op::Adds, Op::Adc]),
            BinaryOp::Sub => Some([Op::Subs, Op::Sbc]),
            BinaryOp::And => Some([Op::And; 2]),
            BinaryOp::Or => Some([Op::Orr; 2]),
            BinaryOp::Xor => Some([Op::Eor; 2]),
            BinaryOp::Mul => return self.wide_product(inst),
            _ => None,
        };
        if let Some(ops) = words {
            return self.wide_words(inst, [inst.ops[0], inst.ops[1]], ops);
        }
        if op != BinaryOp::Shl && op != BinaryOp::Shr && op != BinaryOp::UShr {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unsupported AArch64 i128 division",
            )?)?
            .into());
        }
        self.pair(inst.ops[0], 9, 10)?;
        if inst.ops[1].is(ValueKind::Integer)
            && let bits = self.body_.literals[inst.ops[1].index as usize]
            && (bits.high, bits.low / 128) == (0, 0)
        {
            self.wide_shift_by(op, bits.low as u32)?;
        } else {
            self.pair(inst.ops[1], 11, 15)?;
            self.wide_shift(op)?;
        }
        self.save_words(inst.result, [9, 10])
    }

    pub(super) fn wide(&mut self, inst: &Instruction) -> Result<bool, Error> {
        match inst.op {
            Opcode::Binary => self.wide_binary(inst)?,
            Opcode::Unary if inst.sub == UnaryOp::Neg.0 => {
                self.wide_words(inst, [Value::none(), inst.ops[0]], [Op::Subs, Op::Sbc])?;
            }
            Opcode::Unary => {
                self.pair(inst.ops[0], 9, 10)?;
                match UnaryOp(inst.sub) {
                    UnaryOp::BitNot => {
                        self.out_.emit(Op::Orn, 9, 31, 9, 0)?;
                        self.out_.emit(Op::Orn, 10, 31, 10, 0)?;
                    }
                    UnaryOp::Not => {
                        self.out_.emit(Op::Orr, 9, 9, 10, 0)?;
                        self.out_.emit(Op::Subs, 31, 9, 31, 0)?;
                        self.out_.emit(Op::Csinc, 9, 31, 31, 1 << 12)?;
                        self.constant(10, 0)?;
                    }
                    _ => {
                        return Err(AArch64Error::new(&ByteString::from_bytes(
                            b"unsupported AArch64 i128 unary operation",
                        )?)?
                        .into());
                    }
                }
                self.save_pair(inst.result, 9, 10)?;
            }
            Opcode::Compare => {
                let condition = self.wide_compare(inst)?;
                self.set_condition(inst.result, condition)?;
            }
            Opcode::Convert | Opcode::FenvConvert => {
                let op = ConvertOp(inst.sub);
                let from = convert_source_type(inst);
                if op == ConvertOp::Trunc {
                    self.pair(inst.ops[0], 9, 10)?;
                    self.save(9, inst.result, false)?;
                } else if op == ConvertOp::SExt || op == ConvertOp::ZExt {
                    self.value(9, inst.ops[0], from)?;
                    self.extend(9, integer_bits(from.kind()), op == ConvertOp::SExt)?;
                    if op == ConvertOp::SExt {
                        self.constant(10, 63)?;
                        self.out_.emit(Op::Asr, 10, 9, 10, 0)?;
                    } else {
                        self.constant(10, 0)?;
                    }
                    self.save_pair(inst.result, 9, 10)?;
                } else {
                    return Err(AArch64Error::new(&ByteString::from_bytes(
                        b"unsupported AArch64 i128 floating conversion",
                    )?)?
                    .into());
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
