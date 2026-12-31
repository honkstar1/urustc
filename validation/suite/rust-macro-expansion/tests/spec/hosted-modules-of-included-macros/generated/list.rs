macro_rules! parts {
    ($($name:ident: $path:literal),*) => {
        $(part!($name, $path);)*
    };
}

parts!(first: "parts/first.rs");
part!(third);

pub mod inner {
    part!(second, "second.rs");
}
