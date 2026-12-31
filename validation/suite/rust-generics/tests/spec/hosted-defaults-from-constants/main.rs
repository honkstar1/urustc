//! The default of a const parameter can name a constant whose value needs
//! impls: of `Copy`, of a marker trait or of a trait with constants. Some of
//! them name the type whose default it is.

#[derive(Clone, Copy)]
struct Mark {
    size: usize,
}

const MARKS: [Mark; 3] = [Mark { size: 4 }; 3];

const fn widest() -> usize {
    let mut most = 0;
    let mut at = 0;
    while at < MARKS.len() {
        let mark = MARKS[at];
        let same = mark;
        if mark.size > most {
            most = same.size;
        }
        at += 1;
    }
    most
}

/// `Copy` of an element, and copies of a local.
struct Marks<const LEN: usize = { MARKS.len() * widest() }> {
    data: [u8; LEN],
}

trait Room {
    const ROOM: usize;
}

impl<T: Copy> Room for T {
    const ROOM: usize = size_of::<T>() * 2;
}

const BYTES: usize = <u32 as Room>::ROOM;

/// The search for `u32: Copy` passes the impl below, whose type has the
/// default that is being computed.
#[derive(Clone)]
struct Buffer<const LEN: usize = BYTES> {
    data: [u8; LEN],
}

impl Copy for Buffer {}

struct Handle<const LEN: usize = { <u16 as Shared>::COUNT }>(*const [u8; LEN]);

unsafe impl Send for Handle {}

trait Shared {
    const COUNT: usize;
}

impl<T: Send + Sync> Shared for T {
    const COUNT: usize = 5;
}

/// A constant in the header of an impl.
trait Length {
    fn length(&self) -> usize;
}

impl Length for [u8; MARKS.len()] {
    fn length(&self) -> usize {
        MARKS.len()
    }
}

/// Its own default decides whether this one is `Copy`.
#[cfg(cycle)]
struct Itself<const LEN: usize = { <Itself as Room>::ROOM }>;
#[cfg(cycle)]
impl Clone for Itself {
    fn clone(&self) -> Self {
        *self
    }
}
#[cfg(cycle)]
impl Copy for Itself {}

#[cfg(moved)]
struct Moved;
#[cfg(moved)]
struct Repeated<const LEN: usize = { [Moved; 2].len() }>;

fn sent<T: Send>(value: T) -> T {
    value
}

fn main() {
    let marks: Marks = Marks { data: [1; 12] };
    let buffer: Buffer = Buffer { data: [2; 8] };
    let copy = buffer;
    println!("{} {} {}", marks.data.len(), buffer.data.len(), copy.data.len());
    let handle: Handle = Handle(&[0; 5]);
    println!("{}", unsafe { &*sent(handle).0 }.len());
    println!("{}", [0; 3].length());
}
