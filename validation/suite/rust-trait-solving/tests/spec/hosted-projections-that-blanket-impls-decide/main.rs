//! `impl<T: Plain> Store for T` gives a type its `Item` only if the type is
//! `Plain`. Otherwise another impl must, wherever it stands. The method of an
//! impl and its callers have to agree on the one `Item` that there is.

trait Store {
    type Item;
}

trait Plain {}

impl<T: Plain> Store for T {
    type Item = [usize; 3];
}

trait Load {
    type From: Store;
    fn load(&self) -> <Self::From as Store>::Item;
}

/// Knows `Item` only as the projection.
fn load<L: Load>(from: &L) -> <L::From as Store>::Item {
    from.load()
}

struct Numbers;

impl Plain for Numbers {}

struct First;

impl Load for First {
    type From = Numbers;
    fn load(&self) -> [usize; 3] {
        [3, 8, 4]
    }
}

struct Texts;

impl Store for Texts {
    type Item = String;
}

struct Second;

impl Load for Second {
    type From = Texts;
    fn load(&self) -> String {
        String::from("text")
    }
}

/// `Words` is not `Plain`. If this `load` were accepted, `load(&Third)` would
/// take the array for a `String`.
#[cfg(confused)]
mod confused {
    use super::{Load, Store};

    pub struct Third;

    impl Load for Third {
        type From = Words;
        fn load(&self) -> [usize; 3] {
            [3, 8, 4]
        }
    }

    pub struct Words;

    impl Store for Words {
        type Item = String;
    }
}

fn main() {
    println!("{:?}", load(&First));
    println!("{:?}", load(&Second));
    #[cfg(confused)]
    {
        let text: String = load(&confused::Third);
        println!("a text of {} bytes", text.len());
        std::mem::forget(text);
    }
}
