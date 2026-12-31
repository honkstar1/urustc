//! One comma can follow the predicate of `cfg!`, as in the attributes `cfg`
//! and `cfg_attr`. A macro that forwards its arguments may leave one there.

macro_rules! choose {
    ($($predicate:tt)*) => {
        if cfg!($($predicate)*) { "yes" } else { "no" }
    };
}

#[cfg(all())]
fn configured() -> &'static str {
    "first"
}

#[cfg(any())]
fn configured() -> &'static str {
    "second"
}

#[cfg_attr(all(), derive(Debug))]
struct Shown;

fn main() {
    println!("{} {}", cfg!(all(),), cfg!(any(all(), any(),),));
    println!("{} {}", choose!(not(all()),), choose!(not(any())));
    println!("{} {Shown:?}", configured());

    #[cfg(two_commas)]
    println!("{}", cfg!(all(),,));
    #[cfg(second_predicate)]
    println!("{}", cfg!(all(), any()));
    #[cfg(comma_alone)]
    println!("{}", cfg!(,));
}
