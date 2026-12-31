//! A client reaches an implementation through the trait and the type it is
//! for. It need not be able to name their arguments, as those are inferred.

use requests::{Codes, Request, Table};

fn main() {
    println!("{}", Request::new().port(8080).send());
    println!("{} {}", Request::DEFAULT, Request::default().send());
    println!("{}", "abc".first().number());
    println!("{} {}", Vec::<_>::ROWS, <(_, u8)>::ROWS);
    #[cfg(private_method)]
    println!("{}", Request::default().number());
    #[cfg(private_name)]
    println!("{}", size_of::<requests::Unset>());
}
