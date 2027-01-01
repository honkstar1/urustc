//! Entries of all kinds that write down when they run.
extern crate proc_macro;

use proc_macro::{TokenStream, TokenTree};
use std::sync::Mutex;

static STEPS: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn step(kind: &str, item: TokenStream) {
    let mut trees = item.into_iter();
    trees.find(|tree| matches!(tree, TokenTree::Ident(word) if ["struct", "fn", "mod"].contains(&word.to_string().as_str())));
    let name = trees.next().expect("a name");
    STEPS.lock().unwrap().push(format!("{kind}:{name}"));
}

/// The tokens in the item's helper attribute `#[helper(..)]`.
fn given(item: TokenStream, helper: &str) -> TokenStream {
    let attributes = item.into_iter().filter_map(|tree| match tree {
        TokenTree::Group(group) => Some(group.stream().into_iter().collect::<Vec<_>>()),
        _ => None,
    });
    let given = attributes.filter_map(|words| match words.as_slice() {
        [TokenTree::Ident(word), TokenTree::Group(tokens)] if word.to_string() == helper => {
            Some(tokens.stream())
        }
        _ => None,
    });
    given.collect()
}

/// `say!(name tokens)` writes down the name and becomes the tokens.
#[proc_macro]
pub fn say(input: TokenStream) -> TokenStream {
    let mut trees = input.into_iter();
    let name = trees.next().expect("a name").to_string();
    STEPS.lock().unwrap().push(name);
    trees.collect()
}

/// What has run so far.
#[proc_macro]
pub fn steps(_input: TokenStream) -> TokenStream {
    let steps = STEPS.lock().unwrap().join(" ");
    format!("{steps:?}").parse().expect("a string")
}

/// Becomes the tokens in `#[one(..)]`.
#[proc_macro_derive(One, attributes(one))]
pub fn one(item: TokenStream) -> TokenStream {
    step("One", item.clone());
    given(item, "one")
}

/// Becomes the tokens in `#[two(..)]`.
#[proc_macro_derive(Two, attributes(two))]
pub fn two(item: TokenStream) -> TokenStream {
    step("Two", item.clone());
    given(item, "two")
}

/// Keeps the item and adds its own tokens after it.
#[proc_macro_attribute]
pub fn mark(tokens: TokenStream, item: TokenStream) -> TokenStream {
    step("mark", item.clone());
    item.into_iter().chain(tokens).collect()
}
