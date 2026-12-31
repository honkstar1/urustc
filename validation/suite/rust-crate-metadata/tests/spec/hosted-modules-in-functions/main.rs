//! Functions may declare modules with one name. What is in such a module has a
//! symbol and a type name of its own, which the function is part of.

use library::{checksum, names, parity};

fn main() {
    let digits = [4, 0, 1, 9];
    println!("{} {}", checksum(&digits), parity(&digits));
    println!("{:?}", library::table::WEIGHTS);
    println!("{:?}", names());
}
