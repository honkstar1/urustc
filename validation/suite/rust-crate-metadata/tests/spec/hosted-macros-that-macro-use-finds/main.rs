//! `#[macro_use] extern crate` brings in the macros that the crate's root
//! binds, and they hide those of the standard library. The ones that the root
//! imports for itself are among them, but the lint `private_macro_use` denies
//! their use.

#[macro_use]
extern crate shapes;

mod inner {
    pub fn show(sides: [u32; 2]) {
        println!("{} {}", sides[0], sides[1]);
    }
}

#[cfg(by_name)]
#[macro_use(square)]
extern crate shapes as named;

#[cfg(by_path)]
use shapes::square as other;

fn main() {
    inner::show(vec![2, 3]);
    println!("{} {}", double!(4), shapes::volume(2));
    std::println!("{:?}", std::vec![6; 2]);
    #[cfg(private)]
    println!("{}", square!(5));
    #[cfg(hidden)]
    println!("{}", matches!(5, 1..9));
}
