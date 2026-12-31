//! The clauses of its impl or trait decide the type of an associated
//! constant: with `S: Scale<Unit = u8>`, `S::Unit` is `u8`.

struct Range<U> {
    from: U,
    to: U,
}

trait Scale {
    type Unit;
    const FIRST: Self::Unit;
    const RANGE: Range<Self::Unit>;
}

struct Percent;

impl Scale for Percent {
    type Unit = u8;
    const FIRST: u8 = 1;
    const RANGE: Range<u8> = Range { from: 0, to: 100 };
}

/// The scale below it, with another start.
struct Shifted<S>(S);

impl<S: Scale<Unit = u8>> Scale for Shifted<S> {
    type Unit = S::Unit;
    const FIRST: S::Unit = 5;
    const RANGE: Range<Self::Unit> = Range {
        from: Self::FIRST,
        to: S::RANGE.to,
    };
}

/// A value of the other constant's type.
struct Same<S>(S);

impl<S: Scale<Unit = u8>> Scale for Same<S> {
    type Unit = u8;
    const FIRST: u8 = S::FIRST;
    const RANGE: Range<S::Unit> = S::RANGE;
}

impl<S: Scale<Unit = u8>> Same<S> {
    const ENDS: [S::Unit; 2] = [S::RANGE.from, 7u8];
    const LAST: u8 = Self::ENDS[1];
}

trait Small: Scale<Unit = u8> {
    const HALF: Self::Unit = 50;
    const SUM: u8 = Self::HALF + Self::FIRST;
}

impl Small for Percent {}

// The clause says what the type is, not that any type will do.
#[cfg(wider)]
impl<S: Scale<Unit = u8>> Scale for (S,) {
    type Unit = S::Unit;
    const FIRST: S::Unit = 5u16;
    const RANGE: Range<u8> = S::RANGE;
}

// Without an equality `S::Unit` is a type of its own.
#[cfg(open)]
impl<S: Scale> Scale for (S,) {
    type Unit = S::Unit;
    const FIRST: S::Unit = 5;
    const RANGE: Range<S::Unit> = S::RANGE;
}

fn show<S: Scale<Unit = u8>>() {
    println!("{} {}..{}", S::FIRST, S::RANGE.from, S::RANGE.to);
}

fn main() {
    show::<Percent>();
    show::<Shifted<Percent>>();
    show::<Same<Shifted<Percent>>>();
    println!("{} {}", Same::<Percent>::LAST, Percent::SUM);
}
