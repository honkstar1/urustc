//! Widening a `_Float16` where no compiler runtime is linked by default:
//! Microsoft's libraries have no `__extendhfsf2`.
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Place, RValue};
use super::lowir_instruction_h::Value;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_types_h::{BinaryOp, ConvertOp, Type as IrType, TypeKind as IrKind};

/// The distance between the two exponent biases, in a `float`'s exponent field.
const REBIAS: u64 = (127 - 15) << 23;
const EXPONENT_ONE: u64 = 1 << 23;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    /// The `float` of a half's value, by its bits. A subnormal half takes the
    /// smallest normal exponent and then loses the implied one by a
    /// subtraction of normal numbers, so flushed denormals do not change it.
    #[inline(never)]
    pub(super) fn microsoft_half_widened(&self, half: &RValue) -> Result<RValue, EmissionFailure> {
        let word = IrType::scalar(IrKind::I32);
        let float = IrType::scalar(IrKind::F32);
        let bits = IrType::scalar(IrKind::U16);
        let bits = crate::compat::cpp_try!(self.same_bits(half, bits));
        let bits = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, word, &bits));
        let with = |op, left: &RValue, right: u64| -> Result<RValue, EmissionFailure> {
            let right = crate::compat::cpp_try!(self.integer(word, right));
            self.binary(op, word, left, &right, 0)
        };
        let sign = crate::compat::cpp_try!(with(BinaryOp::And, &bits, 0x8000));
        let sign = crate::compat::cpp_try!(with(BinaryOp::Shl, &sign, 16));
        let magnitude = crate::compat::cpp_try!(with(BinaryOp::And, &bits, 0x7fff));
        let magnitude = crate::compat::cpp_try!(with(BinaryOp::Shl, &magnitude, 13));
        // One for a zero or subnormal, and for an infinity or NaN.
        let subnormal = crate::compat::cpp_try!(with(BinaryOp::Sub, &magnitude, EXPONENT_ONE));
        let subnormal = crate::compat::cpp_try!(with(BinaryOp::UShr, &subnormal, 31));
        let special = crate::compat::cpp_try!(with(BinaryOp::Add, &magnitude, EXPONENT_ONE));
        let special = crate::compat::cpp_try!(with(BinaryOp::UShr, &special, 28));
        let special = crate::compat::cpp_try!(with(BinaryOp::Mul, &special, REBIAS));
        let implied = crate::compat::cpp_try!(with(BinaryOp::Shl, &subnormal, 23));
        let excess =
            crate::compat::cpp_try!(with(BinaryOp::Mul, &subnormal, REBIAS + EXPONENT_ONE));
        let mut wide = crate::compat::cpp_try!(with(BinaryOp::Add, &magnitude, REBIAS));
        for addend in [&implied, &special] {
            wide = crate::compat::cpp_try!(self.binary(BinaryOp::Add, word, &wide, addend, 0));
        }
        let wide = crate::compat::cpp_try!(self.same_bits(&wide, float));
        let excess = crate::compat::cpp_try!(self.same_bits(&excess, float));
        let wide = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, float, &wide, &excess, 0));
        let wide = crate::compat::cpp_try!(self.same_bits(&wide, word));
        let wide = crate::compat::cpp_try!(with(BinaryOp::And, &wide, 0x7fff_ffff));
        let wide = crate::compat::cpp_try!(self.binary(BinaryOp::Or, word, &wide, &sign, 0));
        self.same_bits(&wide, float)
    }

    fn same_bits(&self, value: &RValue, ty: IrType) -> Result<RValue, EmissionFailure> {
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::SoftFloat, value.r#type)
        ));
        crate::compat::cpp_try!(self.store(value.r#type, value, &storage));
        if value.r#type.is_object() {
            storage.storage = crate::compat::cpp_try!(self.address_of(&storage));
        }
        self.load(ty, &storage)
    }
}
