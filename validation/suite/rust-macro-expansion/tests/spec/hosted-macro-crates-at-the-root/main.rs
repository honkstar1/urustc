//! `#[macro_use] extern crate` brings a crate's macros into scope for the whole
//! crate, so it stands at the crate's root. In a module an `extern crate` only
//! names the crate.

#[macro_use]
extern crate std as library;

mod inner {
    extern crate std as renamed;

    pub fn total(values: &[u32]) -> u32 {
        renamed::assert!(!values.is_empty());
        values.iter().sum()
    }

    #[cfg(below)]
    mod deeper {
        #[macro_use]
        extern crate std as again;
    }
}

#[cfg(in_a_body)]
fn body() {
    #[macro_use]
    extern crate std as again;
}

fn main() {
    let values = library::vec![1, 2, 3];
    println!("{}", inner::total(&values));
}
