//! Aggregate const arguments that cross a crate's border, of a generic type.

use levels::{Accepts, Filter, Level, limit, narrow, only_narrow};

// Inferred from the other crate's only implementation, and written here.
fn main() {
    println!("{:?} {:?}", limit("text"), limit(&[0u8][..]));
    println!("{:?}", <str as Accepts<{ Level::At(3) }>>::limit("text"));

    let own: Filter<{ Level::Between { low: 5, high: 6 } }> = narrow();
    println!("{} {:?}", own.passes(6), only_narrow(own));
    println!("{:?}", only_narrow(Filter));
    println!("{:?}", Filter::<{ Level::At(9) }>::LEVEL);
    println!("{}", Filter::<{ Level::Off }>.passes(200));
    println!("{}", std::any::type_name::<Filter<{ Level::At(255) }>>());
}
