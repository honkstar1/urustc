//! A lifetime that occurs only in an impl's clauses is any that fits, also
//! inside a projection: `Sealed for Mapped<I, F>` holds if `F` takes
//! `<I as Input<'_>>::Span` at some lifetime.

trait Input<'s> {
    type Span;
    fn span(&self) -> Self::Span;
}

struct Text<'s>(&'s str);

impl<'s> Input<'s> for Text<'s> {
    type Span = (usize, &'s str);
    fn span(&self) -> Self::Span {
        (self.0.len(), self.0)
    }
}

trait Convert<T> {
    type To;
    fn convert(&self, from: T) -> Self::To;
}

struct Length;

impl Convert<(usize, &str)> for Length {
    type To = usize;
    fn convert(&self, (length, _): (usize, &str)) -> usize {
        length
    }
}

struct Mapped<I, F>(I, F);

trait Sealed {
    const NAME: &'static str;
}

impl<'s, I: Input<'s>, F: Convert<I::Span>> Sealed for Mapped<I, F> {
    const NAME: &'static str = "mapped";
}

trait Stream<'s>: Sealed {
    type Token;
    fn token(&self) -> Self::Token;
}

// The supertrait's impl has its own `'s`.
impl<'s, I: Input<'s>, F: Convert<I::Span>> Stream<'s> for Mapped<I, F> {
    type Token = F::To;
    fn token(&self) -> F::To {
        self.1.convert(self.0.span())
    }
}

#[cfg(other_input)]
struct Pair<I, F>(I, F);
#[cfg(other_input)]
impl<'s, I: Input<'s>, F: Convert<I::Span>> Sealed for Pair<I, F> {
    const NAME: &'static str = "pair";
}
#[cfg(other_input)]
impl<'s, I: Input<'s>, F: Convert<usize>> Stream<'s> for Pair<I, F> {
    type Token = F::To;
    fn token(&self) -> F::To {
        self.1.convert(0)
    }
}

fn read<'s, S: Stream<'s>>(stream: &S) -> (&'static str, S::Token) {
    (S::NAME, stream.token())
}

fn main() {
    let text = String::from("river");
    println!("{:?}", read(&Mapped(Text(&text), Length)));
}
