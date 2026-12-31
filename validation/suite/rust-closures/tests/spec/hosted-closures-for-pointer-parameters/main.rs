//! A closure takes its signature from a parameter `op: fn(&Input<'text>) ->
//! &'text str`. `'text` is the lifetime that the call gives the function with
//! this parameter, and none of the function that writes the closure.

struct Input<'text>(&'text str);

/// A position in a text that is kept elsewhere.
struct Cursor<'text, 'rest>(&'rest mut &'text str);

fn apply<'text>(input: &Input<'text>, op: fn(&Input<'text>) -> &'text str) -> &'text str {
    op(input)
}

fn step<'text: 'rest, 'rest>(
    cursor: &mut Cursor<'text, 'rest>,
    op: fn(&mut Cursor<'text, 'rest>) -> &'text str,
) -> Word<'text> {
    op(cursor);
    Word(op(cursor))
}

fn letter<'text>(cursor: &mut Cursor<'text, '_>) -> &'text str {
    let (first, rest) = cursor.0.split_at(1);
    *cursor.0 = rest;
    first
}

/// `'text` is not the first lifetime here, as it is in `apply`.
fn whole<'other, 'text>(_: &'other str, input: &Input<'text>) -> &'text str {
    apply(input, |input| input.0)
}

struct Word<'text>(&'text str);

impl<'text> Word<'text> {
    fn first(input: &Input<'text>, count: &usize) -> &'text str {
        let found = apply(input, |input: &_| input.0.split(' ').next().unwrap_or(""));
        &found[..*count]
    }

    fn second<'rest>(cursor: &mut Cursor<'text, 'rest>) -> Word<'text> {
        step(cursor, |cursor: &mut _| letter(cursor))
    }

    #[cfg(shorter)]
    fn escapes<'short>(input: &Input<'short>) -> &'text str {
        apply(input, |input| input.0)
    }
}

#[cfg(borrowed)]
fn borrowed<'a, 'text>(input: &'a Input<'text>, op: fn(&Input<'text>) -> String) -> &'text str {
    let local = op(input);
    apply(&Input(&local), |input| input.0)
}

fn main() {
    let text = String::from("some text");
    let (found, word) = {
        let input = Input(&text);
        (whole("other", &input), Word::first(&input, &3))
    };
    println!("{found}: {word}");

    let mut rest = text.as_str();
    let second = Word::second(&mut Cursor(&mut rest));
    println!("{} {rest}", second.0);
}
