// The float functions that `std` takes from the C library: stated to have C
// linkage, their names tell the backend what they compute. It can work out the
// cosine of a constant, take a sine and a cosine of one value from one call, and
// multiply for a square. None of them unwinds.
// The declarations are checked in LowIR, the values here: at every level the
// ones of the library, up to the digits printed.
use std::hint::black_box;

#[unsafe(no_mangle)]
pub fn cosine(x: f32) -> f32 {
    x.cos()
}

#[unsafe(no_mangle)]
pub fn circle(x: f64) -> (f64, f64) {
    (x.sin(), x.cos())
}

#[unsafe(no_mangle)]
pub fn power(x: f64, y: f64) -> f64 {
    x.powf(y)
}

#[unsafe(no_mangle)]
pub fn known_angle() -> f32 {
    (5.0 * std::f32::consts::PI / 180.0).cos()
}

fn main() {
    println!("known {:.6} {:.6}", known_angle(), 0.47f32.cos());
    println!("signs {:?} {:?} {:?}", (-0.0f32).sin(), 0.0f32.cos(), f32::INFINITY.cos().is_nan());
    for x in [0.0f64, 0.5, -1.25, 3.0, 100.0, 1e6] {
        let (sine, cosine_of) = circle(black_box(x));
        let (s, c) = (black_box(x).sin(), black_box(x).cos());
        println!("circle {x} {sine:.9} {cosine_of:.9} {}", sine == s && cosine_of == c);
        println!("cosine {:.5}", cosine(black_box(x as f32)));
    }
    let bases = [2.0f64, 0.25, -3.0, 0.0, -0.0, 1e200, 1e-200, f64::INFINITY, f64::NEG_INFINITY, f64::NAN];
    for x in bases {
        let x = black_box(x);
        println!("powers {:?} {:?} {:?} {:?} {:?}", x.powf(0.0), x.powf(1.0), x.powf(2.0), x.powf(0.5), x.powf(-1.0));
        assert!(power(x, 2.0).to_bits() == x.powf(2.0).to_bits() || x.is_nan());
    }
}
