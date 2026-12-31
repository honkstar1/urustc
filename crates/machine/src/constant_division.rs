use super::lowir_instruction_h::Value;
use super::lowir_program_h::FunctionBody;
use super::lowir_records_h::convert_source_type;
use super::lowir_types_h::{BinaryOp, ConvertOp, Opcode, ValueKind, integer_bits, is_unsigned};

pub struct UnsignedMagic {
    pub multiplier: u64,
    pub shift: u32,
    pub add: bool,
}
pub struct SignedMagic {
    pub multiplier: i64,
    pub shift: u32,
}
pub struct WordMagic {
    pub multiplier: u64,
    pub shift: u32,
}

/// How many of the lower bits of an unsigned dividend of `bits` bits can be set. A
/// shorter dividend has a shorter factor.
pub fn dividend_bits(body: &FunctionBody, value: Value, bits: u32) -> u32 {
    let Some(temp) = (value.is(ValueKind::Temp))
        .then(|| body.temps.get(value.index as usize))
        .flatten()
    else {
        return bits;
    };
    let own = match temp.r#type.kind() {
        kind if is_unsigned(kind) => integer_bits(kind),
        _ => bits,
    };
    let Some(def) = body.instructions.get(temp.def as usize) else {
        return own.min(bits);
    };
    let literal = |v: Value| {
        let known = v.is(ValueKind::Integer);
        known.then(|| body.literals[v.index as usize].low)
    };
    let length = |largest: u64| 64 - largest.leading_zeros();
    let known = match def.op {
        Opcode::Convert if def.sub == ConvertOp::ZExt.0 => {
            integer_bits(convert_source_type(def).kind())
        }
        Opcode::Load => def.limit().map_or(bits, |limit| length(limit - 1)),
        Opcode::Binary if def.sub == BinaryOp::And.0 => literal(def.ops[1]).map_or(bits, length),
        Opcode::Binary if def.sub == BinaryOp::UShr.0 => literal(def.ops[1])
            .filter(|&count| count < u64::from(bits) && integer_bits(def.r#type.kind()) == bits)
            .map_or(bits, |count| bits - count as u32),
        _ => bits,
    };
    // A Boolean is a number of one bit here, whatever its type says.
    known.min(own).min(bits).max(1)
}

/// The smallest factor and shift that divide a number of `precision` bits by `d`:
/// `x / d == (x * multiplier) >> shift`. The multiplier has at most one bit more
/// than `x`.
pub fn word_magic(d: u64, precision: u32) -> WordMagic {
    let mut bits = 0;
    while (1u64 << bits) < d {
        bits += 1;
    }
    let mut shift = 32 + bits;
    let mut low = (1u64 << shift) / d;
    let mut high = ((1u64 << shift) + (1u64 << (shift - precision))) / d;
    while shift > 0 && (low >> 1) < (high >> 1) {
        low >>= 1;
        high >>= 1;
        shift -= 1;
    }
    WordMagic {
        multiplier: high,
        shift,
    }
}
impl WordMagic {
    /// The factor for which the quotient is the upper word of a product of two
    /// words of 64 bits. No shift has to follow, and the factor may need 33 bits.
    pub fn upper(&self) -> u64 {
        self.multiplier << (64 - self.shift)
    }
}
pub fn unsigned_magic<const BITS: u32>(d: u64) -> UnsignedMagic {
    let top = 1u64 << (BITS - 1);
    let mask = (top - 1) | top;
    let mut magic = UnsignedMagic {
        multiplier: 0,
        shift: 0,
        add: false,
    };
    let nc = mask - (0u64.wrapping_sub(d) & mask) % d;
    let mut p = BITS - 1;
    let mut q1 = top / nc;
    let mut r1 = top - q1 * nc;
    let mut q2 = (top - 1) / d;
    let mut r2 = (top - 1) - q2 * d;
    let mut delta: u64;
    loop {
        p += 1;
        if r1 >= nc - r1 {
            q1 = 2u64.wrapping_mul(q1).wrapping_add(1) & mask;
            r1 = 2u64.wrapping_mul(r1).wrapping_sub(nc);
        } else {
            q1 = 2u64.wrapping_mul(q1) & mask;
            r1 = 2u64.wrapping_mul(r1);
        }
        if r2.wrapping_add(1) >= d - r2 {
            if q2 >= top - 1 {
                magic.add = true;
            }
            q2 = 2u64.wrapping_mul(q2).wrapping_add(1) & mask;
            r2 = 2u64.wrapping_mul(r2).wrapping_add(1).wrapping_sub(d);
        } else {
            if q2 >= top {
                magic.add = true;
            }
            q2 = 2u64.wrapping_mul(q2) & mask;
            r2 = 2u64.wrapping_mul(r2).wrapping_add(1);
        }
        delta = d - 1 - r2;
        if !(p < 2 * BITS && (q1 < delta || (q1 == delta && r1 == 0))) {
            break;
        }
    }
    magic.multiplier = q2.wrapping_add(1) & mask;
    magic.shift = p - BITS;
    magic
}
pub fn narrow_unsigned_magic(d: u64, bits: u32) -> UnsignedMagic {
    let log = 64 - (d - 1).leading_zeros();
    let mut magic = UnsignedMagic {
        multiplier: 0,
        shift: log,
        add: false,
    };
    let low = (1u128 << (64 + log)) / u128::from(d);
    let high = ((1u128 << (64 + log)) + (1u128 << (64 + log - bits))) / u128::from(d);
    let mut lo = low;
    let mut hi = high;
    while magic.shift > 0 && lo >> 1 < hi >> 1 {
        lo >>= 1;
        hi >>= 1;
        magic.shift -= 1;
    }
    magic.multiplier = hi as u64;
    magic
}
pub fn signed_magic<const BITS: u32>(d: i64) -> SignedMagic {
    let top = 1u64 << (BITS - 1);
    let ad = if d < 0 {
        0u64.wrapping_sub(d as u64)
    } else {
        d as u64
    };
    let t = top + u64::from(d < 0);
    let anc = t - 1 - t % ad;
    let mut p = BITS - 1;
    let mut q1 = top / anc;
    let mut r1 = top - q1 * anc;
    let mut q2 = top / ad;
    let mut r2 = top - q2 * ad;
    let mut delta: u64;
    loop {
        p += 1;
        q1 = 2u64.wrapping_mul(q1);
        r1 = 2u64.wrapping_mul(r1);
        if r1 >= anc {
            q1 = q1.wrapping_add(1);
            r1 -= anc;
        }
        q2 = 2u64.wrapping_mul(q2);
        r2 = 2u64.wrapping_mul(r2);
        if r2 >= ad {
            q2 = q2.wrapping_add(1);
            r2 -= ad;
        }
        delta = ad - r2;
        if !(q1 < delta || (q1 == delta && r1 == 0)) {
            break;
        }
    }
    let raw = if d < 0 {
        0u64.wrapping_sub(q2.wrapping_add(1))
    } else {
        q2.wrapping_add(1)
    };
    let multiplier = if BITS == 32 {
        i64::from(raw as i32)
    } else {
        raw as i64
    };
    SignedMagic {
        multiplier,
        shift: p - BITS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers next to the multiples of `d`, where a quotient changes.
    fn edges(d: u64, limit: u64) -> impl Iterator<Item = u64> {
        let last = limit / d;
        let near = [0, 1, 2, 3, last / 3, last / 2, last.saturating_sub(1), last];
        (near.into_iter())
            .flat_map(move |q| [(q * d).saturating_sub(1), q * d, q * d + 1, q * d + d - 1])
            .chain([limit / 2, limit / 2 + 1, limit - 1, limit])
            .filter(move |&x| x <= limit)
    }

    #[test]
    fn small_words_divide_exactly() {
        for d in 2..=255u64 {
            let magic = word_magic(d, 8);
            assert!(magic.multiplier < 1 << 9);
            for x in 0..=255u64 {
                assert_eq!((x * magic.multiplier) >> magic.shift, x / d, "{x} / {d}");
            }
        }
        for d in 2..=65535u64 {
            let magic = word_magic(d, 16);
            assert!(magic.multiplier < 1 << 17);
            for x in edges(d, 65535) {
                assert_eq!((x * magic.multiplier) >> magic.shift, x / d, "{x} / {d}");
            }
        }
    }

    #[test]
    fn words_divide_exactly() {
        let mut long = 0;
        for step in 0..200_000u64 {
            let d = match step {
                0..70_000 => step + 2,
                _ => (step.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 33).max(2),
            };
            if d.is_power_of_two() {
                continue;
            }
            let magic = word_magic(d, 32);
            long += u32::from(magic.multiplier >> 32 != 0);
            for x in edges(d, u64::from(u32::MAX)) {
                let product = u128::from(x) * u128::from(magic.multiplier);
                assert_eq!((product >> magic.shift) as u64, x / d, "{x} / {d}");
                let upper = u128::from(x) * u128::from(magic.upper());
                assert_eq!((upper >> 64) as u64, x / d, "{x} / {d}");
            }
        }
        assert!(long > 10_000);
    }
}
