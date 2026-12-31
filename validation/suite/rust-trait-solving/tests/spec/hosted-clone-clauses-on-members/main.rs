//! `T::Word: Clone` is a clause like any other: a struct that states it proves
//! what its fields need, and a method of an impl may state `Self::Elem: Copy`
//! with the type that the impl gives `Elem`.

trait Language {
    type Word;
}

trait Steps {
    type State;
    fn start(&self) -> Self::State;
}

struct Text<L: Language>(Vec<L::Word>);

impl<L> Steps for Text<L>
where
    L: Language,
    L::Word: Clone,
{
    type State = std::vec::IntoIter<L::Word>;

    fn start(&self) -> Self::State {
        self.0.clone().into_iter()
    }
}

struct Running<S: Steps> {
    state: S::State,
}

struct Reader<L>
where
    L: Language,
    L::Word: Clone,
{
    first: Running<Text<L>>,
}

#[cfg(no_clause)]
struct Writer<L: Language> {
    first: Running<Text<L>>,
}

trait Storage {
    type Elem;
    fn elems(&self) -> &[Self::Elem];
}

impl<T> Storage for Vec<T> {
    type Elem = T;

    fn elems(&self) -> &[T] {
        self
    }
}

trait View {
    type Elem;

    fn copy_to<'out>(&self, out: &'out mut Vec<Self::Elem>) -> &'out [Self::Elem]
    where
        Self::Elem: Copy;
}

struct Reversed<S>(S);

impl<T, S: Storage<Elem = T>> View for Reversed<S> {
    type Elem = T;

    fn copy_to<'out>(&self, out: &'out mut Vec<T>) -> &'out [T]
    where
        T: Copy,
    {
        out.extend(self.0.elems().iter().rev());
        out
    }
}

struct English;

impl Language for English {
    type Word = &'static str;
}

fn main() {
    let text = Text::<English>(vec!["one", "two"]);
    let mut reader = Reader::<English> {
        first: Running {
            state: text.start(),
        },
    };
    println!("{:?} {:?}", reader.first.state.next(), text.0);

    let mut out = vec![0];
    println!("{:?}", Reversed(vec![1, 2, 3]).copy_to(&mut out));
}
