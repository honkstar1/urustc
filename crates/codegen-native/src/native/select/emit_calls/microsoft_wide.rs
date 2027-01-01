//! `__int128` by Microsoft's 64-bit convention: an argument is the address of
//! a 16-byte-aligned copy that the caller makes, a result comes in XMM0.

use super::*;
use crate::call_abi_h::ArgLayout;
use crate::mir_h::{R11, XMM0};

impl<'q> Selecting<'q> {
    pub fn wide_by_address(&self) -> bool {
        is_msvc(self.program().target)
    }

    fn wide_copy(&mut self, to: Operand, from: Operand) -> Result<(), EmitError> {
        self.emit2(Op::Wide, TypeKind::I128, to, from)?.sub = WideOp::Move.0;
        Ok(())
    }

    /// A 16-byte frame copy of `value`, which may exist only as its two words.
    fn wide_in_frame(&mut self, value: Value) -> Result<Operand, EmitError> {
        let Some(words) = self.wide_parts(value) else {
            let from = self.memory_value_operand(value, Type::scalar(TypeKind::I128))?;
            let copy = Operand::make_frame(self.frame_alloc(16, 16)?);
            self.wide_copy(copy, from)?;
            return Ok(copy);
        };
        let copy = Operand::make_frame(self.frame_alloc(16, 16)?);
        for (half, word) in [(0, words.lo), (8, words.hi)] {
            let m = self.wide_word_move(word, copy.displaced(half))?;
            if !m.address && (m.src.kind == OperandKind::Imm || m.src.kind == OperandKind::Symbol) {
                let scratch = Operand::make_reg(self.state_.emit_scratch_);
                self.emit2(Op::Mov, TypeKind::Void, scratch, m.src)?;
                self.emit2(Op::Store, m.r#type, m.dst, scratch)?;
            } else {
                self.emit_move(m)?;
            }
        }
        Ok(copy)
    }

    /// Copies an argument that goes by address, passes the copy's address
    /// where `arg` says, and tells whether it was one.
    pub(super) fn stage_wide(
        &mut self,
        value: Value,
        ty: Type,
        arg: ArgLayout,
        parts: &[ArgPart],
        masks: (&mut u32, &mut u32),
    ) -> Result<bool, EmitError> {
        let wide = ty.kind() == TypeKind::I128 || ty.is_object() && ty.bytes() == 16;
        if !wide || parts[arg.first_part as usize].size != 8 || !self.wide_by_address() {
            return Ok(false);
        }
        let copy = self.wide_in_frame(value)?;
        let source = ArgumentSource {
            ty: self.program().pointer_type(),
            value_type: TypeKind::Ptr,
            src: copy,
            src_type: TypeKind::Void,
            address: true,
            i386_pair: false,
        };
        if arg.cls == ArgClass::Memory {
            self.stage_stack_argument(parts[arg.first_part as usize], source)?;
        } else {
            self.stage_register_argument(arg, parts, source, false, 0, masks)?;
        }
        Ok(true)
    }

    /// Reads parameter `p` through the address that came for it.
    pub(super) fn load_wide_parameter(&mut self, p: u32) -> Result<(), EmitError> {
        let arg = self.state_.entry_layout_.args[p as usize];
        let part = self.state_.entry_layout_.parts[arg.first_part as usize];
        let mut base = part.reg;
        if base == kNoReg {
            base = R11;
            let at = 2 * self.stack_word() as i32 + part.stack;
            self.emit2(
                Op::Load,
                TypeKind::Ptr,
                Operand::make_reg(base),
                Operand::make_frame(at),
            )?;
        }
        let home = self.home_of(p)?;
        let to = self.frame_home_operand(home, 0);
        for half in [0, 8] {
            let from = Operand::make_mem(base, half, kNoReg, 1);
            self.emit2(Op::Load, TypeKind::I64, Operand::make_reg(RAX), from)?;
            self.emit2(
                Op::Store,
                TypeKind::I64,
                to.displaced(half),
                Operand::make_reg(RAX),
            )?;
        }
        self.state_.temps_[p as usize].flags |= TF_HOMED;
        Ok(())
    }

    /// The next slot of a variadic list holds the address of the value.
    pub fn emit_wide_va_arg(&mut self, inst: &Instruction, list: Operand) -> Result<(), EmitError> {
        let address = Operand::make_frame(self.frame_alloc(8, 8)?);
        self.emit2(Op::VaArg, TypeKind::Ptr, address, list)?;
        let base = self.state_.select_scratch_;
        self.emit2(Op::Load, TypeKind::Ptr, Operand::make_reg(base), address)?;
        let home = self.memory_result(inst)?;
        self.wide_copy(home, Operand::make_mem(base, 0, kNoReg, 1))
    }

    pub(super) fn return_wide_in_xmm0(&mut self, value: Value) -> Result<(), EmitError> {
        let from = self.wide_in_frame(value)?;
        self.emit2(Op::FMov, TypeKind::I128, Operand::make_reg(XMM0), from)?;
        self.emit(Op::Ret, TypeKind::Void)?;
        Ok(())
    }
}
