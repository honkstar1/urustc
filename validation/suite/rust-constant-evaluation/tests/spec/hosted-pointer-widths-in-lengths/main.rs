//! An array length may ask for the size of a pointer before the pointee's
//! fields are known. The pointer is wide if the pointee's last field is
//! unsized, under the arguments that the pointee has there.

use std::mem::size_of;
use std::rc::Rc;

type Text = str;

/// Each pointee is declared after the length that asks about it.
struct Lens {
    plain: [u8; size_of::<*const Plain>()],
    bytes: [u8; size_of::<*const Bytes>()],
    named: [u8; size_of::<&Named>()],
    nested: [u8; size_of::<&Nested>()],
}

struct Plain {
    _bytes: [u8; 9],
}

struct Bytes {
    _first: u8,
    _rest: [u8],
}

struct Named {
    _first: u8,
    _rest: Text,
}

struct Nested {
    _first: u8,
    _rest: Bytes,
}

/// One declaration, and a width for each argument.
struct OfSized([u8; size_of::<&Outer<u8>>()]);
struct OfText([u8; size_of::<&Outer<str>>()]);
struct OfObject([u8; size_of::<&Outer<dyn Fn()>>()]);

struct Outer<T: ?Sized>((), Inner<T>);

struct Inner<T: ?Sized> {
    _first: u8,
    _rest: T,
}

/// The last field's type is what an impl says.
struct Projected([u8; size_of::<*const Row<u8>>()]);

struct Row<T: Shape> {
    _first: T,
    _rest: T::Tail,
}

trait Shape {
    type Tail: ?Sized;
}

impl Shape for u8 {
    type Tail = [u16];
}

/// `Links` and the struct that its pointer leads to name each other.
struct Links {
    next: [u8; size_of::<*const Chain>()],
}

struct Chain {
    _links: [u8; size_of::<Links>()],
    _rest: [u8],
}

/// Pointers of the library.
struct Shared([u8; size_of::<Rc<Lens>>()]);
struct SharedText([u8; size_of::<Option<Rc<str>>>()]);

const THIN: usize = size_of::<usize>();

fn words(bytes: &[u8]) -> usize {
    bytes.len() / THIN
}

fn main() {
    let lens = Lens {
        plain: [0; size_of::<*const Plain>()],
        bytes: [0; size_of::<*const Bytes>()],
        named: [0; size_of::<&Named>()],
        nested: [0; size_of::<&Nested>()],
    };
    println!(
        "{} {} {} {}",
        words(&lens.plain),
        words(&lens.bytes),
        words(&lens.named),
        words(&lens.nested)
    );
    let (sized, text) = (OfSized([0; THIN]), OfText([0; 2 * THIN]));
    let object = OfObject([0; 2 * THIN]);
    println!(
        "{} {} {}",
        words(&sized.0),
        words(&text.0),
        words(&object.0)
    );
    println!("{}", words(&Projected([0; 2 * THIN]).0));
    println!(
        "{}",
        words(
            &Links {
                next: [0; 2 * THIN]
            }
            .next
        )
    );
    let (shared, text) = (Shared([0; THIN]), SharedText([0; 2 * THIN]));
    println!("{} {}", words(&shared.0), words(&text.0));
}
