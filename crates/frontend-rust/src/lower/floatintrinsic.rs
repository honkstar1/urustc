//! Float math intrinsics at runtime: std's `f32` and `f64` methods call
//! core's declared float intrinsics, which lower as the reference's do
//! (and rustc's at `-O0` on the x86-64 baseline):
//!
//! - the square root is LowIR's: every processor has an instruction for it,
//!   and Rust's has no `errno` to set;
//! - so are rounding down, up, toward zero and to even where the platform
//!   has instructions for them. On WebAssembly this is a must: the library
//!   defines `floor` itself by this intrinsic. On x86-64 a function has
//!   them that enables SSE4.1, as every one does on macOS, whose C library
//!   has no `roundeven`;
//! - so is the fused multiply-add where the function's processor has one;
//! - other rounding, fused multiply-add, exponential, logarithm, power and
//!   sine/cosine kernels call their C library function
//!   ([`crate::lowered::FLOAT_KERNELS`]: `floorf64` calls
//!   `floor`, `round_ties_even_f32` calls `roundevenf`), declared once
//!   when first called under its linker name, which a compatible foreign
//!   declaration (std's `cmath`, a program's own) shares;
//! - `powif32`/`powif64` call the program's square-and-multiply helper
//!   `rg.powi.f32`/`rg.powi.f64`, compiler-rt's `__powisf2`/`__powidf2`
//!   (the base squared per exponent bit, the product inverted for a
//!   negative exponent);
//! - `fmuladdf32`/`fmuladdf64` multiply, then add, unfused;
//! - `fadd_algebraic` and its kind, whose operations may be regrouped, are
//!   the plain operators ([`crate::types::constintrinsic::algebraic`]).
//!
//! Rust 1.101 has one generic function for all types of such a kernel,
//! `floor::<f64>`, which is known here by its older name
//! ([`crate::types::constintrinsic::float_name`]).
//!
//! In a constant ([`const_float`]), core's `const fn` float methods
//! evaluate as rustc's interpreter computes them: `abs`, `copysign`,
//! `min` and `max` (const since Rust 1.85), the rounding methods (1.90)
//! and `mul_add` (1.94).

use std::borrow::Cow;

use super::ahead::Want;
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::bodies::Rvalue;
use crate::literal::FloatTy;
use crate::lowered::{
    BinOp, FLOAT_KERNELS, Inst, LitKind, Operand, Pred, SYM_FLOAT, Sym, Term, Ty, UnOp, VecOp,
};
use crate::names::NONE;
use crate::types::constintrinsic::{algebraic, float_name};
use crate::types::ty::{TyId, as_float};
use urc_lowir::lowir_types_h::VectorOp;

/// Intrinsic `name` over `targs` as this module knows it
/// ([`crate::types::constintrinsic::float_name`]).
pub(super) fn known_name<'n>(name: &'n str, targs: &[TyId]) -> Cow<'n, str> {
    match targs {
        [t] => as_float(*t).map_or(Cow::Borrowed(name), |float| float_name(name, float)),
        _ => Cow::Borrowed(name),
    }
}

/// Float intrinsic `name` over argument bits `args` at compile time: its
/// result's bits and byte width, or `None` for another intrinsic
/// ([`crate::types::constintrinsic::float_kernel`]'s rule, shared with the
/// typer's machine).
pub(super) fn const_float(name: &str, targs: &[TyId], args: &[u128]) -> Option<(u128, u32)> {
    let float = match targs {
        [t] => as_float(*t)?,
        _ => FloatTy::from_suffix(&name[name.rfind('f')?..])?,
    };
    let bits = crate::types::constintrinsic::float_kernel(name, float, args)?;
    Some((bits, float.bits() / 8))
}

impl Lower<'_> {
    /// Float intrinsic `name` over argument values `args`: its result
    /// operand, or `None` for another intrinsic.
    pub(super) fn float_intrinsic_call(
        &mut self,
        frame: Frame,
        (name, targs): (&str, &[TyId]),
        args: &[u32],
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        if let (Some(op), &[t], &[left, right]) = (algebraic(name), targs, args) {
            let operation = (t, Rvalue::Binary { op, left, right });
            let soft = self.soft_operation(frame, operation, node)?;
            return Ok(Some(match soft {
                Some(soft) => soft,
                None => (self.binary(frame, t, op, left, right, node)?, NONE),
            }));
        }
        let fused = match name {
            "fmuladdf32" => Some(Ty::F32),
            "fmuladdf64" => Some(Ty::F64),
            _ => None,
        };
        let kernel = FLOAT_KERNELS.iter().position(|k| k.0 == name);
        if fused.is_none() && kernel.is_none() {
            return self.soft_intrinsic_call(frame, (name, targs), args, node);
        }
        let arity = match kernel {
            Some(k) => usize::from(FLOAT_KERNELS[k].3),
            None => 3,
        };
        if args.len() != arity {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let mut operands = Vec::with_capacity(arity);
        for &arg in args {
            operands.push(self.operand(frame, arg, node)?);
        }
        if kernel.is_none() {
            let ty = fused.expect("a multiply-add");
            let product = self.bin(BinOp::Mul, ty, operands[0], operands[1]);
            return Ok(Some((
                Some(self.bin(BinOp::Add, ty, product, operands[2])),
                NONE,
            )));
        }
        Ok(Some((self.float_kernel_call(name, &operands), NONE)))
    }

    /// A call of float kernel `name` ([`FLOAT_KERNELS`], its arity's
    /// `operands`); `None` for another name (also a SIMD lane's,
    /// [`super::simdkernel`]).
    pub(super) fn float_kernel_call(
        &mut self,
        name: &str,
        operands: &[Operand],
    ) -> Option<Operand> {
        let k = FLOAT_KERNELS.iter().position(|k| k.0 == name)?;
        let ty = FLOAT_KERNELS[k].2;
        let rounding = match name.trim_end_matches("f32").trim_end_matches("f64") {
            "floor" => Some(UnOp::Floor),
            "ceil" => Some(UnOp::Ceil),
            "trunc" => Some(UnOp::Truncate),
            "round_ties_even_" => Some(UnOp::Nearest),
            _ => None,
        };
        if let (Some(op), &[a]) = (rounding, operands) {
            if self.platform.rounds() {
                return Some(self.unary_op(op, ty, a));
            }
            if self.enables("sse4.1") {
                return Some(self.sse_rounding(op, ty, a));
            }
        }
        match (name, operands) {
            ("sqrtf32" | "sqrtf64", &[a]) => return Some(self.unary_op(UnOp::Sqrt, ty, a)),
            ("fmaf32" | "fmaf64", &[a, b, c]) if self.platform.is_arm() || self.enables("fma") => {
                return Some(self.fused(ty, ty == Ty::F64, [a, b, c]));
            }
            _ => {}
        }
        let sym = SYM_FLOAT + k as u32;
        self.demand_proc(sym);
        self.p.args.extend_from_slice(operands);
        let count = operands.len() as u32;
        let call = self.call_site(Operand::Sym(sym), count, u32::MAX, false);
        let dst = self.temp();
        self.emit(Inst::Call { dst, ret: ty, call });
        Some(Operand::Temp(dst))
    }

    /// `a`, a float of type `ty`, rounded by SSE4.1's instruction, whose
    /// immediate names the direction and, by bit 3, silences the exception
    /// for an inexact result.
    fn sse_rounding(&mut self, op: UnOp, ty: Ty, a: Operand) -> Operand {
        let (from, round, to) = match ty {
            Ty::F32 => (VectorOp::Fromf32, VectorOp::Roundss, VectorOp::Tof32),
            _ => (VectorOp::Fromf64, VectorOp::Roundsd, VectorOp::Tof64),
        };
        let direction = match op {
            UnOp::Floor => 1,
            UnOp::Ceil => 2,
            UnOp::Truncate => 3,
            _ => 0,
        };
        let a = self.vector_of(VecOp::new(from), a);
        let rounded = self.vector(VecOp::with(round, direction | 8), a, a);
        self.vector_of(VecOp::new(to), rounded)
    }

    /// Demands float kernel `sym`: a C function is declared unless a
    /// compatible declaration already took its name.
    pub(super) fn demand_float(&mut self, sym: Sym) {
        if self.wants(Want::Procedure(sym)) {
            return;
        }
        let bit = 1u64 << (sym - SYM_FLOAT);
        if self.demand.floats & bit != 0 {
            return;
        }
        self.demand.floats |= bit;
        let helper = FLOAT_KERNELS[(sym - SYM_FLOAT) as usize].1 == "powi";
        if helper || self.link_float(sym) {
            self.demand.queue.push_back(sym);
        }
    }

    /// Float kernel `sym`'s declaration, or the `powi` helper.
    pub(super) fn float_kernel(&mut self, sym: Sym) {
        let (_, name, ty, arity) = FLOAT_KERNELS[(sym - SYM_FLOAT) as usize];
        if name == "powi" {
            return self.powi_helper(sym, ty);
        }
        self.p.c_library.insert(sym, ());
        let at = self.p.types.len() as u32;
        self.p
            .types
            .extend(std::iter::repeat_n(ty, usize::from(arity)));
        self.p.functions.push(crate::lowered::Function {
            sym,
            params: at,
            param_count: u32::from(arity),
            slots: at,
            slot_count: 0,
            ret: ty,
            objs: self.p.objs.len() as u32,
            noreturn: false,
            entry: false,
            blocks: self.p.blocks.len() as u32,
            blocks_end: self.p.blocks.len() as u32,
            declare: true,
            abi: u32::MAX,
            weak: false,
        });
        self.state_c_style();
    }

    /// `rg.powi.F(x, n)`: `x` squared per bit of `|n|`, the product of the
    /// set bits' powers inverted when `n` is negative.
    fn powi_helper(&mut self, sym: Sym, ty: Ty) {
        self.begin();
        let params = self.p.types.len() as u32;
        self.p.types.extend_from_slice(&[ty, Ty::I32]);
        let one = match ty {
            Ty::F32 => self.p.lit(u128::from(1f32.to_bits()), LitKind::F32),
            _ => self.p.lit(u128::from(1f64.to_bits()), LitKind::F64),
        };
        let (base, product, rest) = (self.slot(ty), self.slot(ty), self.slot(Ty::I32));
        let [
            negated,
            positive,
            head,
            step,
            multiply,
            next,
            square,
            done,
            inverse,
            plain,
        ] = [(); 10].map(|()| self.label());
        self.store(ty, Operand::Param(0), base);
        self.store(ty, one, product);
        let negative = self.cmp(Pred::Lt, Ty::I32, Operand::Param(1), Operand::Int(0));
        self.terminate(Term::Branch {
            cond: negative,
            then: negated,
            els: positive,
        });
        self.start(negated);
        let magnitude = self.bin(BinOp::Sub, Ty::I32, Operand::Int(0), Operand::Param(1));
        self.store(Ty::I32, magnitude, rest);
        self.terminate(Term::Jump(head));
        self.start(positive);
        self.store(Ty::I32, Operand::Param(1), rest);
        self.terminate(Term::Jump(head));
        self.start(head);
        let bits = self.load(Ty::I32, rest);
        let more = self.cmp(Pred::Ne, Ty::I32, bits, Operand::Int(0));
        self.terminate(Term::Branch {
            cond: more,
            then: step,
            els: done,
        });
        self.start(step);
        let low = self.bin(BinOp::And, Ty::I32, bits, Operand::Int(1));
        let set = self.cmp(Pred::Ne, Ty::I32, low, Operand::Int(0));
        self.terminate(Term::Branch {
            cond: set,
            then: multiply,
            els: next,
        });
        self.start(multiply);
        let (p, b) = (self.load(ty, product), self.load(ty, base));
        let scaled = self.bin(BinOp::Mul, ty, p, b);
        self.store(ty, scaled, product);
        self.terminate(Term::Jump(next));
        self.start(next);
        let shifted = self.bin(BinOp::UShr, Ty::I32, bits, Operand::Int(1));
        self.store(Ty::I32, shifted, rest);
        let left = self.cmp(Pred::Ne, Ty::I32, shifted, Operand::Int(0));
        self.terminate(Term::Branch {
            cond: left,
            then: square,
            els: done,
        });
        self.start(square);
        let b = self.load(ty, base);
        let squared = self.bin(BinOp::Mul, ty, b, b);
        self.store(ty, squared, base);
        self.terminate(Term::Jump(head));
        self.start(done);
        self.terminate(Term::Branch {
            cond: negative,
            then: inverse,
            els: plain,
        });
        self.start(inverse);
        let p = self.load(ty, product);
        let inverted = self.bin(BinOp::Div, ty, one, p);
        self.terminate(Term::Return {
            ty,
            value: inverted,
        });
        self.start(plain);
        let p = self.load(ty, product);
        self.terminate(Term::Return { ty, value: p });
        self.finish(sym, params, 2, ty, false, false);
    }
}
