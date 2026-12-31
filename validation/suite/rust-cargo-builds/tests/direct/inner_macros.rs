//! `local_inner_macros` puts `$crate::` before the macros that an exported
//! macro calls by their names alone.
pub use inner_macros_host::with_check;

/// `named!` comes back from `with_check!` and still means the one here.
#[macro_export(local_inner_macros)]
macro_rules! checked {
    ($($item:item)*) => {
        $crate::with_check! { $($item)* named! { inner } }
    };
}

#[doc(hidden)]
#[macro_export(local_inner_macros)]
macro_rules! named {
    ($name:ident) => {
        pub fn $name() -> &'static str {
            text!($name)
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! text {
    ($name:ident) => {
        stringify!($name)
    };
}
