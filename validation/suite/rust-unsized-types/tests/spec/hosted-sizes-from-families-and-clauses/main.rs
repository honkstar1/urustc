//! A struct's last field can have the type that an impl gives a family. The
//! impl of `Owned<N>` sizes the struct for every `N` and `T`, also in a
//! signature. A clause `[T]: Collected` sizes the slice itself.

trait Storage {
    type Slots<T>: ?Sized;
}

struct Owned<const N: usize>;

impl<const N: usize> Storage for Owned<N> {
    type Slots<T> = [T; N];
}

struct Viewed;

impl Storage for Viewed {
    type Slots<T> = [T];
}

struct Ring<T, S: Storage> {
    next: usize,
    slots: S::Slots<T>,
}

impl<T: Copy, const N: usize> Ring<T, Owned<N>> {
    fn filled(value: T) -> Self {
        Ring {
            next: 0,
            slots: [value; N],
        }
    }

    fn view(&mut self) -> &mut Ring<T, Viewed> {
        self
    }
}

impl<T> Ring<T, Viewed> {
    fn push(&mut self, value: T) -> T {
        let at = self.next;
        self.next = (at + 1) % self.slots.len();
        std::mem::replace(&mut self.slots[at], value)
    }
}

/// The struct is a part of the parameter and of the result.
fn exchange<T, const N: usize>(
    pair: (Ring<T, Owned<N>>, Ring<T, Owned<N>>),
) -> [Ring<T, Owned<N>>; 2] {
    [pair.1, pair.0]
}

#[cfg(viewed_result)]
fn viewed<T>() -> Ring<T, Viewed> {
    loop {}
}

#[cfg(undecided)]
fn undecided<T, S: Storage>(ring: Ring<T, S>) {}

/// `FromIterator` requires `Sized`.
trait Collected<T> {
    fn collected(first: T, second: T) -> Self;
}

macro_rules! collected {
    ($($kind:ty),*) => {$(
        impl<T> Collected<T> for $kind
        where
            Self: FromIterator<T>,
        {
            fn collected(first: T, second: T) -> Self {
                [first, second].into_iter().collect()
            }
        }
    )*};
}

// No call can meet the clause of the second one.
collected!(Vec<T>, [T]);

/// This trait does not.
#[cfg(unsized_clause)]
trait Named {}

#[cfg(unsized_clause)]
fn first<T>(_: &[T]) -> [T]
where
    [T]: Named,
{
    loop {}
}

fn main() {
    let mut ring = Ring::<char, Owned<3>>::filled('-');
    println!("{} {:?}", ring.view().push('a'), ring.slots);

    let [mut ring, other] = exchange((ring, Ring::filled('.')));
    println!("{} {:?}", ring.view().push('b'), ring.slots);
    println!("{} {:?}", other.next, other.slots);
    println!("{:?}", Vec::collected(1, 2));
}
