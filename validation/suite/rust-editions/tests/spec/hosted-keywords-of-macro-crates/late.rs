//! Edition 2024 reserves `gen` too. The macros of older crates work here.

pub fn lines() -> Vec<String> {
    middle::numbered!["one", "two"]
}

pub fn sums() -> Vec<u32> {
    early::doubled![1, 1 + 1]
}

/// Runs statements of the caller within a list.
#[macro_export]
macro_rules! listed {
    ($($statement:tt)*) => {
        vec![{ $($statement)* }]
    };
}

/// A raw identifier is a name in each edition.
#[macro_export]
macro_rules! raw {
    ($value:expr) => {{
        let r#gen = $value;
        r#gen + 1
    }};
}

/// This `gen` is a keyword, so the macro is of no use, also to a caller whose
/// edition has no such keyword.
#[macro_export]
macro_rules! plain {
    ($value:expr) => {{
        let gen = $value;
        gen + 1
    }};
}
