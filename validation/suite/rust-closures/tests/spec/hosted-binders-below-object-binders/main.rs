//! The object's `for<'x>` and the pointer's `for<'y>` are two binders, one
//! below the other. A call of the object chooses `'x`, and a call of the pointer
//! that it returns chooses `'y`.

trait Wrap<T>: Fn(T) -> T {}
impl<T, F: Fn(T) -> T> Wrap<T> for F {}

/// Gives its first input, and looks at the second.
type Choose<'x> = for<'y> fn(&'x str, &'y str) -> &'x str;

/// The result doesn't need `hint`, which ends here.
fn choose<'t>(wrap: &dyn for<'x> Wrap<Choose<'x>>, text: &'t str) -> &'t str {
    let hint = text.len().to_string();
    let choose = wrap(|text, hint| match hint {
        "4" => &text[1..],
        _ => text,
    });
    choose(text, &hint)
}

/// A box of an object in the place of the pointer.
type Reader<'x> = Box<dyn for<'y> Fn(&'y str) -> &'x str + 'x>;

fn read<'t>(wrap: &dyn for<'x> Wrap<Reader<'x>>, texts: &'t [&'t str]) -> Vec<&'t str> {
    let read = wrap(Box::new(|prefix| {
        let mut found = texts.iter().filter(|text| text.starts_with(prefix));
        found.next().copied().unwrap_or("none")
    }));
    ["p", "m", "x"]
        .iter()
        .map(|prefix| read(&prefix.to_string()))
        .collect()
}

/// `hint` is what `'y` stands for, and not `'x`.
#[cfg(exchanged)]
fn exchanged<'t>(wrap: &dyn for<'x> Wrap<Choose<'x>>, text: &'t str) -> &'t str {
    let hint = text.len().to_string();
    wrap(|text, _| text)(&hint, text)
}

fn main() {
    let text = String::from("plum");
    println!("{}", choose(&|choose| choose, &text));
    println!("{}", choose(&|_| |text, _| &text[..2], "melon"));
    println!("{:?}", read(&|reader| reader, &["melon", &text]));
}
