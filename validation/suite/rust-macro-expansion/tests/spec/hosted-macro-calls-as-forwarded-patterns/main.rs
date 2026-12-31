//! An `expr` fragment may stand in a pattern if it is a literal. A macro call
//! in the fragment is judged by what it expands to: a literal, a negated one
//! or, as the bound of a range, a path to a constant.

macro_rules! choose {
    ($value:expr; $($key:expr => $result:expr;)* else $other:expr) => {
        match $value {
            $($key => $result,)*
            _ => $other,
        }
    };
}

macro_rules! within {
    ($value:expr, $low:expr, $high:expr) => {
        matches!($value, $low..=$high)
    };
}

macro_rules! first {
    ($value:expr, $key:expr) => {
        if let Some($key) = $value { "yes" } else { "no" }
    };
}

macro_rules! lowest {
    () => {
        -5
    };
}

/// Expands to a call again.
macro_rules! unit {
    ($name:ident) => {
        concat!("unit ", stringify!($name))
    };
}

const HIGHEST: i32 = 9;

macro_rules! highest {
    () => {
        HIGHEST
    };
}

macro_rules! sum {
    () => {
        1 + 1
    };
}

fn code(name: &str) -> u8 {
    choose!(name;
        stringify!(Sterm) => 1;
        concat!("A", "Term") => 2;
        unit!(metre) => 3;
        "other" => 4;
        else 0
    )
}

fn main() {
    let codes = ["Sterm", "ATerm", "unit metre", "other", "x"].map(code);
    println!("{codes:?}");
    println!("{}", choose!(-5; lowest!() => "low"; else "high"));
    let inside = [-6, -5, 9, 10].map(|n| within!(n, lowest!(), highest!()));
    println!("{inside:?}");
    println!("{}", first!(Some("q"), stringify!(q)));
    println!("{}", first!(Some(true), cfg!(any())));
    #[cfg(operator)]
    println!("{}", choose!(2; sum!() => 1; else 0));
    #[cfg(constant)]
    println!("{}", choose!(9; highest!() => 1; else 0));
    println!("{}", sum!());
}
