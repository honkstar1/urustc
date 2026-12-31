// A function's hidden result type and another value that the same expression
// destroys: each runs its own destructor, on its own fields.
#![allow(dead_code, unused_must_use)]

struct Note(&'static str);

impl Drop for Note {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Failure(Note, u64);

// The owner of the note comes first in `Failure` and last in `Steps`.
struct Steps<'a, T>(&'a T, u64, Note);

impl<'a, T> Iterator for Steps<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.1 = self.1.checked_sub(1)?;
        Some(self.0)
    }
}

struct Source<'a, T> {
    id: u64,
    item: &'a T,
    note: Note,
}

impl<T> Drop for Source<'_, T> {
    fn drop(&mut self) {
        println!(
            "source {} of {} bytes, {}",
            self.id,
            size_of::<T>(),
            self.note.0
        );
    }
}

impl<'a, T> Source<'a, T> {
    // The call takes the receiver; its result is of another type.
    fn steps(self, count: u64) -> impl Iterator<Item = &'a T> + use<'a, T> {
        Steps(self.item, count, Note("steps of a source"))
    }

    // Both are sources, of different items.
    fn replaced<U>(self, item: &'a U) -> impl Sized + use<'a, T, U> {
        Source {
            id: self.id + 1,
            item,
            note: Note("replaced"),
        }
    }
}

fn source(item: &u8) -> Source<'_, u8> {
    Source {
        id: 1,
        item,
        note: Note("first"),
    }
}

fn steps(item: &u8) -> Result<impl Iterator<Item = &u8>, Failure> {
    match *item {
        0 => Err(Failure(Note("failure"), 9)),
        _ => Ok(Steps(item, 2, Note("steps"))),
    }
}

// `?` leaves the error or the iterator, both at one expression.
fn count(item: &u8) -> Result<usize, Failure> {
    steps(item)?;
    println!("dropped at once");
    let some = steps(item)?.next().is_some();
    println!("dropped after the statement");
    Ok(steps(item)?.count() + usize::from(some))
}

fn main() {
    println!("{:?}", count(&5).ok());
    println!("{:?}", count(&0).ok());
    source(&5).steps(3);
    println!("{}", source(&5).steps(3).count());
    source(&5).replaced(&7u64);
    let _kept = source(&5).replaced(&[7u64, 8]);
    println!("end");
}
