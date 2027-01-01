//! Whether `gen` or `async` is a keyword depends on the crate that wrote the
//! token. A macro may use its older crate's names in a newer one, and a newer
//! crate's keyword is no name in an older one. This crate has edition 2021.

fn main() {
    println!("{:?} {:?}", late::lines(), late::sums());
    println!("{:?} {:?}", middle::numbered![7], early::doubled![3]);
    // The statements are this crate's, so `gen` is a name in them.
    let gen = 4;
    println!("{:?}", late::listed! { let gen = gen + 1; gen * 2 });
    println!("{}", late::raw!(gen));
    #[cfg(reserved)]
    println!("{}", late::plain!(gen));
}
