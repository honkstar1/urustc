//! `type_name` names an integer type's last value, and a signed one's first.

use std::any::type_name;

struct Small<const N: u8>;
struct Wide<const N: u128>;
struct Signed<const N: i8>;
struct Letter<const C: char>;
struct Flag<const B: bool>;

fn names<T: ?Sized>() {
    let name = type_name::<T>();
    println!("{}", name.trim_start_matches(concat!(module_path!(), "::")));
}

fn main() {
    names::<Small<0>>();
    names::<Small<254>>();
    names::<Small<255>>();
    names::<Wide<{ u128::MAX }>>();
    names::<Wide<{ u64::MAX as u128 }>>();
    names::<Signed<-128>>();
    names::<Signed<-127>>();
    names::<Signed<-1>>();
    names::<Signed<127>>();
    names::<[(); usize::MAX]>();
    names::<[u8; 255]>();
    names::<Letter<'\n'>>();
    names::<Letter<'\''>>();
    names::<Flag<true>>();
}
