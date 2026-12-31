//! A macro whose output calls a macro of the standard library by its name.
extern crate proc_macro;

use proc_macro::TokenStream;

#[proc_macro]
pub fn with_check(items: TokenStream) -> TokenStream {
    let check = "pub fn checked(value: u8) -> String { assert!(value > 0); format!(\"{value}\") }";
    let mut output: TokenStream = check.parse().unwrap();
    output.extend(items);
    output
}
