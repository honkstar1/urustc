//! Macros that write a part of their output themselves, for
//! `macro_items_user.rs`.
extern crate proc_macro;

use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

/// Adds an item beside the type that derives it.
#[proc_macro_derive(Registered)]
pub fn registered(_: TokenStream) -> TokenStream {
    "pub fn registrations() -> u32 { 1 }".parse().unwrap()
}

/// Adds two functions, one of which calls the other through the type's name,
/// which the program wrote.
#[proc_macro_derive(Counted)]
pub fn counted(item: TokenStream) -> TokenStream {
    let mut words = item
        .into_iter()
        .skip_while(|word| word.to_string() != "struct");
    let name = words.nth(1).unwrap();
    let functions: TokenStream = "{
        unsafe fn first() -> u32 { 2 }
        pub(crate) unsafe fn count() -> u32 { Name::first() }
    }"
    .parse()
    .unwrap();
    let mut out: TokenStream = "impl".parse().unwrap();
    out.extend([name.clone()]);
    out.extend(functions.into_iter().map(|tree| named(tree, &name)));
    out
}

/// `tree` with `name` in place of each `Name`.
fn named(tree: TokenTree, name: &TokenTree) -> TokenTree {
    match tree {
        TokenTree::Group(group) => {
            let inner = group.stream().into_iter().map(|tree| named(tree, name));
            Group::new(group.delimiter(), inner.collect()).into()
        }
        TokenTree::Ident(word) if word.to_string() == "Name" => name.clone(),
        tree => tree,
    }
}

/// Puts a function's body into new braces.
#[proc_macro_attribute]
pub fn traced(_: TokenStream, function: TokenStream) -> TokenStream {
    let rebuild = |tree| match tree {
        TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
            Group::new(Delimiter::Brace, body.stream()).into()
        }
        tree => tree,
    };
    function.into_iter().map(rebuild).collect()
}

/// Passes what a function's body gives to `identity`. The braces around it have
/// the place of the body's own.
#[proc_macro_attribute]
pub fn passed(_: TokenStream, function: TokenStream) -> TokenStream {
    let rebuild = |tree| match tree {
        TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
            let mut value = Group::new(Delimiter::Brace, body.stream());
            value.set_span(body.span());
            let value = TokenTree::from(value).into();
            let mut inner: TokenStream = "core::convert::identity".parse().unwrap();
            inner.extend([TokenTree::from(Group::new(Delimiter::Parenthesis, value))]);
            Group::new(Delimiter::Brace, inner).into()
        }
        tree => tree,
    };
    function.into_iter().map(rebuild).collect()
}

/// Returns its input.
#[proc_macro]
pub fn unchanged(items: TokenStream) -> TokenStream {
    items
}
