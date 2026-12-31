//! Derives whose output names the item. The name has the span of the input,
//! or one of the derive's own.
extern crate proc_macro;

use proc_macro::{Ident, Span, TokenStream, TokenTree};

/// `impl Name for Item`, with a body that names the item once more.
fn implement(item: TokenStream, span: impl Fn(Span) -> Span) -> TokenStream {
    let mut tokens = item.into_iter();
    tokens.find(|token| token.to_string() == "struct");
    let Some(TokenTree::Ident(mut name)) = tokens.next() else {
        panic!("a struct is wanted");
    };
    name.set_span(span(name.span()));
    let text = format!(
        "impl Name for NAME {{
            fn name() -> &'static str {{
                let _: Option<NAME> = None;
                \"{name}\"
            }}
        }}"
    );
    replace(text.parse().unwrap(), &name)
}

fn replace(tokens: TokenStream, name: &Ident) -> TokenStream {
    let replaced = tokens.into_iter().map(|token| match token {
        TokenTree::Ident(word) if word.to_string() == "NAME" => name.clone().into(),
        TokenTree::Group(group) => {
            let inner = replace(group.stream(), name);
            proc_macro::Group::new(group.delimiter(), inner).into()
        }
        other => other,
    });
    replaced.collect()
}

#[proc_macro_derive(NameOfInput)]
pub fn of_input(item: TokenStream) -> TokenStream {
    implement(item, |input| input)
}

#[proc_macro_derive(NameOfCall)]
pub fn of_call(item: TokenStream) -> TokenStream {
    implement(item, |_| Span::call_site())
}

#[proc_macro_derive(NameResolvedAtCall)]
pub fn resolved_at_call(item: TokenStream) -> TokenStream {
    implement(item, |input| input.resolved_at(Span::call_site()))
}

#[proc_macro_derive(NameLocatedAtInput)]
pub fn located_at_input(item: TokenStream) -> TokenStream {
    implement(item, |input| Span::call_site().located_at(input))
}
