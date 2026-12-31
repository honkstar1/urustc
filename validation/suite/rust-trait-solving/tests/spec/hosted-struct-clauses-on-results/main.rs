//! A struct's clause `I::Item: 'a`, written or implied by a field, is about
//! what the item is. The bytes of a borrowed text borrow nothing.

/// The field needs `I::Item: 'a`.
struct Append<'a, I: Iterator> {
    items: I,
    target: &'a mut Vec<I::Item>,
}

impl<I: Iterator> Append<'_, I> {
    fn run(mut self) -> usize {
        let mut count = 0;
        while let Some(item) = self.items.next() {
            self.target.push(item);
            count += 1;
        }
        count
    }
}

/// `target` may be borrowed for longer than `text`.
fn append<'a>(target: &'a mut Vec<u8>, text: &str) -> Append<'a, std::vec::IntoIter<u8>> {
    let first = Append {
        items: text.bytes(),
        target: &mut *target,
    };
    println!("{}", first.run());
    let whole: Append<'a, std::str::Bytes> = Append {
        items: text.bytes(),
        target,
    };
    let target = whole.target;
    Append {
        items: vec![b'!'].into_iter(),
        target,
    }
}

/// Written clauses, on the struct and on each impl.
enum Last<I: Iterator>
where
    I::Item: 'static,
{
    Found(I::Item),
    Nothing,
}

impl<I: Iterator> Last<I>
where
    I::Item: 'static,
{
    const NAME: &str = "last";

    fn of(items: I) -> Self {
        match items.last() {
            Some(item) => Last::Found(item),
            None => Last::Nothing,
        }
    }
}

fn last(text: &str) -> (&'static str, Option<u8>) {
    let name = Last::<std::str::Bytes>::NAME;
    match Last::of(text.bytes()) {
        Last::Found(byte) => (name, Some(byte)),
        Last::Nothing => (name, None),
    }
}

// The words of a text are borrowed from it.
#[cfg(words_in_struct)]
fn words<'a>(target: &'a mut Vec<&'a str>, text: &str) {
    let all: Append<'a, std::str::SplitWhitespace> = Append {
        items: text.split_whitespace(),
        target,
    };
    all.run();
}

#[cfg(words_in_enum)]
fn words(text: &str) -> bool {
    matches!(Last::of(text.split_whitespace()), Last::Nothing)
}

fn main() {
    let mut target = vec![b'>'];
    {
        let text = String::from("river");
        append(&mut target, &text).run();
        println!("{:?} {:?}", last(&text), last(""));
    }
    println!("{}", String::from_utf8_lossy(&target));
}
