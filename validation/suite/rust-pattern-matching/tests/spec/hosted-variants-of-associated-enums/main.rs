//! Patterns that reach a variant or a constant through an associated type.

#[derive(Clone, Copy, Debug, PartialEq)]
enum Color {
    Red,
    Green,
    Mixed(u8),
}

impl Color {
    const GRASS: Color = Color::Green;
}

enum Only {
    One,
}

trait Paint {
    type Color;
}

struct Wall;
struct Door;

impl Paint for Wall {
    type Color = Color;
}

impl Paint for Door {
    type Color = Only;
}

impl Paint for u8 {
    type Color = u8;
}

// A constant of another type with a variant's name.
impl Door {
    #[allow(dead_code, non_upper_case_globals)]
    const Red: u8 = 1;
}

trait Zero {
    const ZERO: Self;
}

impl Zero for u8 {
    const ZERO: u8 = 0;
}

// A variant looks through the reference.
fn referred<T: Paint<Color = Color>>(color: &T::Color) -> u8 {
    match color {
        T::Color::Red => 1,
        <T as Paint>::Color::Green => 2,
        _ => 3,
    }
}

// Variants and constants, each written in several ways.
fn mixed<T: Paint<Color = Color>>(color: T::Color, more: u8) -> u8 {
    match (color, more) {
        (<T as Paint>::Color::Red | T::Color::Green, 0) => 1,
        (<T>::Color::GRASS, _) => 2,
        _ => 3,
    }
}

trait Shade {
    type Kind;
    fn shade(kind: &Self::Kind) -> u8;
    fn level(level: u8) -> u8;
}

impl Shade for Wall {
    type Kind = Color;

    fn shade(kind: &Self::Kind) -> u8 {
        match kind {
            Self::Kind::Red => 1,
            Self::Kind::Mixed(amount) => *amount,
            _ => 0,
        }
    }

    // Both ends of a range.
    fn level(level: u8) -> u8 {
        match level {
            <u8 as Paint>::Color::ZERO..=9 => 1,
            10..<u8 as Paint>::Color::MAX => 2,
            <u8 as Paint>::Color::MAX => 3,
        }
    }
}

fn main() {
    println!("{}", referred::<Wall>(&Color::Red));
    println!("{}", referred::<Wall>(&Color::Green));
    println!(
        "{} {}",
        mixed::<Wall>(Color::Green, 0),
        mixed::<Wall>(Color::Green, 1)
    );
    println!("{}", mixed::<Wall>(Color::Mixed(0), 0));
    println!(
        "{} {}",
        Wall::shade(&Color::Red),
        Wall::shade(&Color::Mixed(7))
    );
    println!(
        "{} {} {}",
        Wall::level(0),
        Wall::level(99),
        Wall::level(255)
    );

    // The target of an assignment.
    let count;
    (<Door as Paint>::Color::One, count) = (Only::One, 3);
    <Door as Paint>::Color::One = Only::One;
    println!("{count}");
}
