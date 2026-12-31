//! A crate that the client doesn't know.

#[macro_export]
macro_rules! square {
    ($n:expr) => {
        $n * $n
    };
}

#[macro_export]
macro_rules! double {
    ($n:expr) => {
        $n + $n
    };
}
