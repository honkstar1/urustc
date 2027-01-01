//! Derives that remember. The statics of a macro crate last for a whole
//! compilation, and its entries run in the order of expansion.
extern crate proc_macro;

use proc_macro::{TokenStream, TokenTree};
use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};

static ENTRIES: AtomicU32 = AtomicU32::new(0);
thread_local! {
    static NAMES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// The name of a struct.
fn name(item: TokenStream) -> String {
    let mut trees = item.into_iter();
    trees.find(|tree| matches!(tree, TokenTree::Ident(word) if word.to_string() == "struct"));
    trees.next().expect("a name").to_string()
}

fn constant(name: &str, constant: &str, value: &str) -> TokenStream {
    let text = format!("impl {name} {{ pub const {constant}: &'static str = {value:?}; }}");
    text.parse().expect("an impl")
}

/// `NUMBER` is how many items had this derive before.
#[proc_macro_derive(Numbered)]
pub fn numbered(item: TokenStream) -> TokenStream {
    let number = ENTRIES.fetch_add(1, Ordering::Relaxed);
    constant(&name(item), "NUMBER", &number.to_string())
}

/// `BEFORE` is the name of the last item that had this derive.
#[proc_macro_derive(Chained)]
pub fn chained(item: TokenStream) -> TokenStream {
    let name = name(item);
    let before = NAMES.with_borrow_mut(|names| {
        names.push(name.clone());
        names.len().checked_sub(2).map(|last| names[last].clone())
    });
    constant(&name, "BEFORE", &before.unwrap_or_default())
}

/// `LENGTH` is that of the item's name. Nothing is remembered.
#[proc_macro_derive(Measured)]
pub fn measured(item: TokenStream) -> TokenStream {
    let name = name(item);
    constant(&name, "LENGTH", &name.len().to_string())
}
