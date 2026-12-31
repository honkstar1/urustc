//! A module's file is looked for beside the file that declares it. In an
//! included file that is the included one, also where a macro called there
//! makes the declaration.

macro_rules! part {
    ($name:ident, $path:literal) => {
        #[path = $path]
        pub mod $name;
    };
    ($name:ident) => {
        pub mod $name;
    };
}

mod made {
    include!("generated/list.rs");

    // This call is in the including file.
    #[cfg(outside)]
    part!(outside, "parts/first.rs");
}

part!(own, "generated/parts/first.rs");

fn main() {
    println!("{} {}", made::first::NAME, made::inner::second::NAME);
    println!("{} {}", made::third::NAME, own::NAME);
}
