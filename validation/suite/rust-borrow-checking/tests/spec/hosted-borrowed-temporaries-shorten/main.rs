//! A call returns `Notes<'static>`. The temporary that holds the result for a
//! mutable borrow may have a shorter lifetime, as a `let mut` may, so it can
//! take a borrow of a local.

struct Notes<'a> {
    title: &'a str,
    lines: Vec<&'a str>,
}

fn empty() -> Notes<'static> {
    Notes {
        title: "notes",
        lines: Vec::new(),
    }
}

fn with_count() -> (Notes<'static>, u8) {
    (empty(), 1)
}

impl<'a> Notes<'a> {
    fn add(&mut self, line: &'a str) -> &mut Notes<'a> {
        self.lines.push(line);
        self
    }
}

/// `notes` holds exactly the lifetime of `line`.
fn add<'a>(line: &'a str, notes: &mut Notes<'a>) -> usize {
    notes.add(line).lines.len()
}

fn show(notes: &Notes) {
    println!("{}: {:?}", notes.title, notes.lines);
}

/// The borrow goes through a reference here, so there is no temporary.
#[cfg(through_reference)]
fn through(notes: &mut Notes<'static>) {
    let text = String::from("short");
    add(&text, &mut *notes);
}

#[cfg(used_later)]
fn later() {
    let notes = &mut empty();
    {
        let text = String::from("short");
        add(&text, notes);
    }
    show(notes);
}

fn main() {
    let text = String::from("local text");
    println!("{}", add(&text, &mut empty()));
    show(empty().add(&text).add("constant"));
    let kept = &mut empty();
    add(&text, kept);
    show(kept);
    let field = &mut with_count().0;
    add(&text, field);
    show(field);
    match empty() {
        ref mut notes => {
            add(&text, notes);
            show(notes);
        }
    }
    let Notes {
        lines: ref mut all, ..
    } = empty();
    all.push(&text);
    println!("{all:?}");
    // A `mut` pattern names a variable of its own as well.
    for mut notes in [empty()] {
        println!("{}", add(&text, &mut notes));
    }
}
