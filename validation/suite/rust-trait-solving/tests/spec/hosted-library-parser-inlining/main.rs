use library::{parse_closure, parse_generic_nested, parse_opaque_nested, ws_tag};

#[cfg(not_a_parser)]
struct NotParser;

#[cfg(not_a_parser)]
fn bad(s: &str) {
    let _ = parse_generic_nested(s, NotParser);
}

fn main() {
    let (_, a) = parse_opaque_nested("alpha").unwrap();
    let (_, b) = parse_generic_nested("beta!", ws_tag()).unwrap();
    let (_, c) = parse_closure("gamma12").unwrap();
    println!("{a} {b} {c}");
}
