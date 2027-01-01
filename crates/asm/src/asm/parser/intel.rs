//! Operands in Intel syntax.
//!
//! An operand is one sum, written in parts: numbers and a symbol, then any
//! number of brackets, which alone may hold registers. It is an address if
//! it has brackets or a symbol without `offset`.

use super::super::asm_model_h::{Register, RegisterBank};
use super::super::asm_registers_cpp::parse_register;
use super::super::assembly_module_text_h::ModuleError;
use super::super::assembly_parser_h::{Address, Operand, OperandKind};
use super::{Parser, alpha, continues_name};
use crate::compat::byte_string::ByteString;

/// How closely an operator binds, from the loosest on.
const OR: u8 = 0;
const XOR: u8 = 1;
const AND: u8 = 2;
const SHIFT: u8 = 3;
const SUM: u8 = 4;
const PRODUCT: u8 = 5;
const TERM: u8 = 6;

/// How deep parentheses and signs may be nested.
const DEPTH: u32 = 256;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operator {
    Or,
    Xor,
    And,
    ShiftLeft,
    ShiftRight,
    Plus,
    Minus,
    Times,
    Divide,
    Modulo,
}

/// The memory width that `word`, in lower case, states before `ptr`, or zero.
pub(super) fn width(word: &[u8]) -> u16 {
    match word {
        b"byte" => 8,
        b"word" => 16,
        b"dword" | b"long" | b"float" => 32,
        b"fword" => 48,
        b"qword" | b"mmword" | b"double" => 64,
        b"tbyte" | b"xword" => 80,
        b"xmmword" => 128,
        b"ymmword" => 256,
        b"zmmword" => 512,
        _ => 0,
    }
}

/// A part of an operand. The displacement of its address holds its number.
struct Part {
    address: Address,
    /// A register alone, which a number may still scale.
    register: Option<Register>,
    /// Whether it names the memory at a symbol.
    memory: bool,
    /// Whether it takes a symbol's address with `offset`.
    offset: bool,
    /// The loosest operator outside of parentheses.
    level: u8,
}

impl Part {
    fn number(value: i64) -> Self {
        Self {
            address: Address {
                displacement: value,
                ..Address::default()
            },
            register: None,
            memory: false,
            offset: false,
            level: TERM,
        }
    }

    fn is_number(&self) -> bool {
        let address = &self.address;
        self.register.is_none()
            && !(address.names_symbol() || address.has_base || address.has_index || address.rip)
    }
}

impl Parser<'_, '_, '_> {
    pub(super) fn intel_operand(&mut self) -> Result<Operand, ModuleError> {
        let bits = self.intel_width()?;
        self.intel_dollars();
        let segment = self.segment_override();
        if segment == 0
            && let Some(register) = self.intel_register()?
        {
            if bits != 0 {
                return self.fail(b"expected an address after assembly memory width");
            }
            return Ok(register);
        }
        let part = self.intel_parts()?;
        let mut result = Operand::default();
        result.address = part.address;
        if part.memory || segment != 0 {
            result.kind = OperandKind::Memory;
            result.bits = bits;
            result.address.segment = segment;
        } else if result.address.names_symbol() {
            result.kind = OperandKind::Symbol;
        } else {
            result.immediate = result.address.displacement as u64;
            result.address.displacement = 0;
        }
        // An address of a number alone may have 64 bits.
        let alone = !(result.address.names_symbol()
            || result.address.has_base
            || result.address.has_index
            || result.address.rip);
        if !alone && i32::try_from(result.address.displacement).is_err() {
            return self.fail(b"assembly address displacement exceeds 32 bits");
        }
        Ok(result)
    }

    /// Skips the mark of AT&T's immediates, which LLVM lets any part of an
    /// expression have here too.
    fn intel_dollars(&mut self) {
        self.space();
        while self.current() == b'$' {
            self.step();
            self.space();
        }
    }

    /// The word at the cursor in lower case. The name of an operand's symbol
    /// is none.
    fn intel_word(&mut self) -> Result<ByteString, ModuleError> {
        self.space();
        if self.symbol_at(self.pos_).is_some() {
            return Ok(ByteString::new());
        }
        let rest = &self.source_[self.pos_..];
        let ends = |c: &u8| !continues_name(*c);
        let length = rest.iter().position(ends).unwrap_or(rest.len());
        let mut word = ByteString::from_bytes(&rest[..length])?;
        word.as_mut_bytes().make_ascii_lowercase();
        Ok(word)
    }

    fn skip(&mut self, count: usize) {
        for _ in 0..count {
            self.step();
        }
    }

    /// A width such as `dword ptr`, or zero.
    fn intel_width(&mut self) -> Result<u16, ModuleError> {
        let word = self.intel_word()?;
        let bits = width(word.as_bytes());
        if bits != 0 {
            self.skip(word.len());
            if self.intel_word()?.as_bytes() != b"ptr" {
                return self.fail(b"expected ptr after assembly memory width");
            }
            self.skip(3);
        }
        Ok(bits)
    }

    /// A register as the whole operand.
    fn intel_register(&mut self) -> Result<Option<Operand>, ModuleError> {
        self.space();
        let mut result = Operand::default();
        if !(self.register_prefix_ && self.current() == b'%') {
            let name = self.intel_word()?;
            let aliases = (self.state_.as_ref()).is_some_and(|state| state.register_aliases);
            let alias = aliases
                && (self.lookup_.as_ref())
                    .is_some_and(|lookup| lookup.register_alias(&name, &mut result.reg));
            if !alias && !parse_register(name.as_bytes(), name.len(), &mut result.reg) {
                return Ok(None);
            }
        }
        result.reg = self.reg()?;
        result.kind = OperandKind::Register;
        result.bits = result.reg.bits;
        Ok(Some(result))
    }

    /// The sum of all parts of an operand.
    fn intel_parts(&mut self) -> Result<Part, ModuleError> {
        self.space();
        let mut all = Part::number(0);
        if self.current() != b'[' {
            all = self.intel_sum(false, OR)?;
        }
        loop {
            self.space();
            let numbers = |part: &Part| part.address.displacement != 0;
            let loose = all.level < SUM;
            if self.current() == b'[' && !all.offset {
                self.step();
                let part = self.intel_sum(true, OR)?;
                self.expect(b']')?;
                // To LLVM the parts are one expression, in which a loose
                // operator applies to more than its own part.
                if loose && numbers(&part) || part.level < SUM && numbers(&all) {
                    return self.fail(b"an operator looser than `+` needs parentheses here");
                }
                all.level = all.level.min(part.level);
                self.join(&mut all, part)?;
                all.memory = true;
                self.intel_field(&mut all)?;
            } else if self.current() == b'-' && !loose {
                all = self.intel_rest(all, false, SUM)?;
            } else {
                return Ok(all);
            }
        }
    }

    /// The field after a bracket: a number that adds to the address.
    fn intel_field(&mut self, part: &mut Part) -> Result<(), ModuleError> {
        self.space();
        let digits = self.source_.get(self.pos_ + 1..).unwrap_or_default();
        if self.current() != b'.' || !digits.first().is_some_and(u8::is_ascii_digit) {
            return Ok(());
        }
        self.step();
        let mut value = 0i64;
        while self.current().is_ascii_digit() {
            value = value * 10 + i64::from(self.current() - b'0');
            if i32::try_from(value).is_err() {
                return self.fail(b"assembly address displacement exceeds 32 bits");
            }
            self.step();
        }
        if part.level < SUM || matches!(self.current(), b'-' | b'+') {
            return self.fail(b"the field of an address needs to be its last number");
        }
        part.address.displacement = part.address.displacement.wrapping_add(value);
        Ok(())
    }

    /// An expression whose operators outside of parentheses bind at least as
    /// closely as `least`. Registers stand only `inside` brackets.
    fn intel_sum(&mut self, inside: bool, least: u8) -> Result<Part, ModuleError> {
        let left = self.intel_term(inside)?;
        self.intel_rest(left, inside, least)
    }

    /// The expression that starts with `left`.
    fn intel_rest(&mut self, mut left: Part, inside: bool, least: u8) -> Result<Part, ModuleError> {
        while let Some((operator, level, length)) = self.intel_operator()? {
            if level < least {
                break;
            }
            self.skip(length);
            self.space();
            if operator == Operator::Minus && self.current() == b'-' {
                return self.fail(b"expected a number after the minus sign");
            }
            let right = self.intel_sum(inside, level + 1)?;
            let loosest = left.level.min(level);
            left = self.intel_combine(left, operator, right)?;
            left.level = loosest;
        }
        Ok(left)
    }

    /// The binary operator at the cursor, how closely it binds and its length.
    fn intel_operator(&mut self) -> Result<Option<(Operator, u8, usize)>, ModuleError> {
        self.space();
        let next = self.source_.get(self.pos_ + 1).copied().unwrap_or(0);
        let word = self.intel_word()?;
        Ok(Some(match (self.current(), word.as_bytes()) {
            (b'|', _) if next != b'|' => (Operator::Or, OR, 1),
            (b'^', _) => (Operator::Xor, XOR, 1),
            (b'&', _) if next != b'&' => (Operator::And, AND, 1),
            (b'<', _) if next == b'<' => (Operator::ShiftLeft, SHIFT, 2),
            (b'>', _) if next == b'>' => (Operator::ShiftRight, SHIFT, 2),
            (b'+', _) => (Operator::Plus, SUM, 1),
            (b'-', _) => (Operator::Minus, SUM, 1),
            (b'*', _) => (Operator::Times, PRODUCT, 1),
            (b'/', _) => (Operator::Divide, PRODUCT, 1),
            (b'%', _) => (Operator::Modulo, PRODUCT, 1),
            (_, b"or") => (Operator::Or, OR, 2),
            (_, b"xor") => (Operator::Xor, XOR, 3),
            (_, b"and") => (Operator::And, AND, 3),
            (_, b"shl") => (Operator::ShiftLeft, SHIFT, 3),
            (_, b"shr") => (Operator::ShiftRight, SHIFT, 3),
            (_, b"mod") => (Operator::Modulo, PRODUCT, 3),
            _ => return Ok(None),
        }))
    }

    fn intel_combine(
        &mut self,
        mut left: Part,
        operator: Operator,
        mut right: Part,
    ) -> Result<Part, ModuleError> {
        if operator == Operator::Plus {
            self.join(&mut left, right)?;
            return Ok(left);
        }
        if operator == Operator::Times {
            if left.is_number() {
                std::mem::swap(&mut left, &mut right);
            }
            if let (Some(register), true) = (left.register, right.is_number()) {
                let mut result = Part::number(0);
                let scale = right.address.displacement as u64;
                self.address_term(&mut result.address, register, Some(scale))?;
                return Ok(result);
            }
        }
        if !right.is_number() {
            let why: &[u8] = match right.register {
                Some(_) => b"an assembly address can only add a register",
                None => b"an assembly address can only add a symbol",
            };
            return self.fail(why);
        }
        let value = right.address.displacement;
        if operator == Operator::Minus {
            self.settle(&mut left)?;
            left.address.displacement = left.address.displacement.wrapping_sub(value);
            return Ok(left);
        }
        if !left.is_number() {
            return self.fail(b"this operator of an assembly address needs numbers");
        }
        let number = left.address.displacement;
        if matches!(operator, Operator::Divide | Operator::Modulo) && value == 0 {
            return self.fail(b"division by zero in an assembly expression");
        }
        let shifts = matches!(operator, Operator::ShiftLeft | Operator::ShiftRight);
        if shifts && !(0..64).contains(&value) {
            return self.fail(b"module expression shift exceeds 63 bits");
        }
        Ok(Part::number(match operator {
            Operator::Or => number | value,
            Operator::Xor => number ^ value,
            Operator::And => number & value,
            Operator::ShiftLeft => number << value,
            Operator::ShiftRight => number >> value,
            Operator::Times => number.wrapping_mul(value),
            Operator::Divide => number.wrapping_div(value),
            Operator::Modulo => number.wrapping_rem(value),
            Operator::Plus | Operator::Minus => unreachable!("sums are done"),
        }))
    }

    /// Makes a register alone the base of its part's address.
    fn settle(&self, part: &mut Part) -> Result<(), ModuleError> {
        match part.register.take() {
            Some(register) => self.address_term(&mut part.address, register, None),
            None => Ok(()),
        }
    }

    /// Adds `part` to `all`.
    fn join(&self, all: &mut Part, mut part: Part) -> Result<(), ModuleError> {
        self.settle(all)?;
        self.settle(&mut part)?;
        let (to, from) = (&mut all.address, &part.address);
        if from.names_symbol() {
            if to.names_symbol() {
                return self.fail(b"invalid assembly symbol expression");
            }
            to.symbol = from.symbol;
            to.local.assign(from.local.as_bytes())?;
            to.relocation = from.relocation;
        }
        if from.rip {
            if to.rip || to.has_base || to.has_index {
                return self.fail(b"invalid RIP-relative assembly address");
            }
            to.rip = true;
        }
        to.displacement = to.displacement.wrapping_add(from.displacement);
        if from.has_base {
            self.address_term(to, from.base, None)?;
        }
        if from.has_index {
            self.address_term(to, from.index, Some(from.scale.into()))?;
        }
        all.memory |= part.memory;
        all.offset |= part.offset;
        Ok(())
    }

    fn intel_term(&mut self, inside: bool) -> Result<Part, ModuleError> {
        self.intel_dollars();
        let word = self.intel_word()?;
        let sign = match (self.current(), word.as_bytes()) {
            (b'(', _) => {
                self.step();
                let mut part = self.nested(|parser| parser.intel_sum(inside, OR))?;
                self.expect(b')')?;
                self.settle(&mut part)?;
                part.level = TERM;
                return Ok(part);
            }
            (b'-', _) => {
                self.step();
                self.space();
                if self.current() == b'-' {
                    return self.fail(b"expected a number after the minus sign");
                }
                true
            }
            (b'~', _) => {
                self.step();
                false
            }
            (_, b"not") => {
                self.skip(3);
                false
            }
            (_, b"offset") => {
                self.skip(6);
                let Some(mut part) = self.intel_symbol()? else {
                    return self.fail(b"expected a symbol after offset");
                };
                (part.offset, part.memory) = (true, false);
                return Ok(part);
            }
            _ => return self.intel_name_or_number(inside),
        };
        let part = self.nested(|parser| parser.intel_term(inside))?;
        if !part.is_number() {
            return self.fail(b"a sign in an assembly address needs a number");
        }
        let value = part.address.displacement;
        Ok(Part::number(if sign {
            value.wrapping_neg()
        } else {
            !value
        }))
    }

    fn intel_name_or_number(&mut self, inside: bool) -> Result<Part, ModuleError> {
        let mut address = Address::default();
        if inside && self.rip_register(&mut address)? {
            let mut part = Part::number(0);
            part.address = address;
            return Ok(part);
        }
        if let Some(part) = self.intel_symbol()? {
            return Ok(part);
        }
        if self.register_start(self.pos_)? {
            if !inside {
                return self.fail(b"an assembly address needs brackets around its registers");
            }
            let mut part = Part::number(0);
            part.register = Some(self.reg()?);
            return Ok(part);
        }
        if self.current() == b'+' {
            return self.fail(b"expected a number in an assembly address");
        }
        Ok(Part::number(self.intel_integer()? as i64))
    }

    /// A symbol or label. One that is a number stands for it.
    fn intel_symbol(&mut self) -> Result<Option<Part>, ModuleError> {
        self.space();
        let mut bound = Operand::default();
        if !self.symbol_term(&mut bound, false)? {
            return Ok(None);
        }
        let mut part = Part::number(bound.immediate as i64);
        if bound.kind != OperandKind::Immediate {
            part.address = bound.address.copy()?;
            part.memory = true;
        }
        Ok(Some(part))
    }

    /// A number, which is hexadecimal if `h` follows its digits.
    fn intel_integer(&mut self) -> Result<u64, ModuleError> {
        let word = self.intel_word()?;
        let digits = match word.as_bytes() {
            [first, .., b'h'] if first.is_ascii_digit() => &word.as_bytes()[..word.len() - 1],
            _ => return self.integer(),
        };
        let digits = digits.strip_prefix(b"0x").unwrap_or(digits);
        let mut value = 0u64;
        for &digit in digits {
            let Some(digit) = char::from(digit).to_digit(16) else {
                return self.fail(b"expected module integer");
            };
            if value >> 60 != 0 {
                return self.fail(b"module integer exceeds 64 bits");
            }
            value = value << 4 | u64::from(digit);
        }
        self.skip(word.len());
        Ok(value)
    }

    /// Reads a nested part of an expression.
    fn nested<T>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<T, ModuleError>,
    ) -> Result<T, ModuleError> {
        if self.depth_ == DEPTH {
            return self.fail(b"assembly expression is nested too deeply");
        }
        self.depth_ += 1;
        let result = read(self);
        self.depth_ -= 1;
        result
    }

    /// The number added to the symbol or label of a branch.
    pub(super) fn intel_addend(&mut self) -> Result<i64, ModuleError> {
        let part = self.intel_rest(Part::number(0), false, SUM)?;
        if !part.is_number() {
            return self.fail(b"a branch names one label or symbol");
        }
        Ok(part.address.displacement)
    }

    /// The label or symbol of a branch that does not start with its name.
    pub(super) fn intel_direct(&mut self) -> Result<Operand, ModuleError> {
        let part = self.intel_sum(false, OR)?;
        if !part.memory {
            return self.fail(b"an assembly branch needs a label or symbol");
        }
        let mut result = Operand::default();
        result.address = part.address;
        result.kind = OperandKind::Symbol;
        if !result.address.local.is_empty() {
            result.kind = OperandKind::Label;
            result.target.assign(result.address.local.as_bytes())?;
            result.address.local.assign(b"")?;
        }
        Ok(result)
    }

    /// Whether an expression at the cursor starts with something else than a
    /// name or label.
    pub(super) fn intel_leads_with_number(&self) -> bool {
        let rest = &self.source_[self.pos_..];
        let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
        let label = digits != 0 && matches!(rest.get(digits), Some(b'f' | b'b'));
        !label && !alpha(self.current())
    }

    /// Whether an Intel branch names the memory that holds its target: by
    /// brackets or a width.
    pub(super) fn intel_indirect(&self) -> bool {
        let rest = &self.source_[self.pos_..];
        let ends = |c: &u8| matches!(c, b'[' | b',' | b'\n' | b';' | b'#');
        let end = rest.iter().position(ends).unwrap_or(rest.len());
        rest.get(end) == Some(&b'[')
            || rest[..end]
                .split(|&c| !alpha(c))
                .filter(|word| !word.is_empty())
                .nth(1)
                .is_some_and(|word| word.eq_ignore_ascii_case(b"ptr"))
    }

    /// Skips the `short` of a jump. The jump's distance decides its length.
    pub(super) fn intel_short(&mut self) -> Result<(), ModuleError> {
        if self.intel_word()?.as_bytes() == b"short" {
            self.skip(5);
            self.space();
        }
        Ok(())
    }

    /// Adds the register `value` to an address: as its base, or times `scale`
    /// as its index.
    fn address_term(
        &self,
        address: &mut Address,
        value: Register,
        scale: Option<u64>,
    ) -> Result<(), ModuleError> {
        if scale.is_some_and(|scale| !matches!(scale, 1 | 2 | 4 | 8)) {
            return self.fail(b"assembly address scale must be 1, 2, 4 or 8");
        }
        if value.bank == RegisterBank::Vector {
            self.address_index(address, &value)?;
            address.index = value;
            address.has_index = true;
            address.scale = scale.unwrap_or(1) as u8;
            return Ok(());
        }
        if address.has_index && address.index.bank == RegisterBank::Vector {
            if address.has_base || scale.is_some() {
                return self.fail(b"invalid or repeated assembly address index");
            }
            address.has_index = false;
            self.address_register(address, &value)?;
            (address.has_index, address.has_base) = (true, true);
            address.base = value;
            return Ok(());
        }
        self.address_register(address, &value)?;
        let stack = |reg: &Register| reg.bank == RegisterBank::Gpr && reg.number == 4;
        if scale.is_none() && !address.has_base {
            address.base = value;
            address.has_base = true;
        } else if !address.has_index && !stack(&value) {
            address.index = value;
            address.has_index = true;
            address.scale = scale.unwrap_or(1) as u8;
        } else if !address.has_index && scale.is_none() && !stack(&address.base) {
            // The stack pointer is no index, but a sum has no order.
            address.index = std::mem::replace(&mut address.base, value);
            address.has_index = true;
            address.scale = 1;
        } else {
            return self.fail(b"invalid or repeated assembly address index");
        }
        Ok(())
    }
}
