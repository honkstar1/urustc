//! An array length can call a constant function whose parameter's type is
//! `<Meter as Port>::Unit`. The impl that says what this is comes later in the
//! file, and is needed to check the call.

trait Port {
    type Unit;
}

const fn read(unit: <Meter as Port>::Unit) -> usize {
    unit.0 as usize
}

/// A tuple struct's constructor is such a function too.
struct Sample(<Meter as Port>::Unit);

const fn sampled() -> usize {
    let sample = Sample(Volt(3));
    let Sample(Volt(n)) = &sample;
    *n as usize
}

const ZERO: Sample = Sample(Volt(0));

struct Called([u8; read(Volt(2))]);
struct Inside([u8; sampled()]);
struct Borrowed(
    [u8; {
        let _zero = &ZERO;
        1
    }],
);

struct Meter;
struct Volt(u8);

impl Port for Meter {
    type Unit = Volt;
}

/// The argument has to be what the impl says.
#[cfg(other_unit)]
struct Other([u8; read(2)]);

fn main() {
    println!("{}", Called([5; 2]).0.len());
    println!("{}", Inside([5; 3]).0.len());
    println!("{}", Borrowed([5; 1]).0.len());
}
