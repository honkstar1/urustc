//! `Item` of an iterator is a part of what the iterator's impl of `Filter`
//! says. This impl comes later. The one for all readers comes before, and is
//! not the one.

trait Parts {
    type Kept;
    type Left;
}

impl<K, L> Parts for (K, L) {
    type Kept = K;
    type Left = L;
}

/// Gives both what it keeps and what it leaves out.
trait Filter {
    type Parts: Parts;
    fn part(&mut self) -> Option<Part<Self::Parts>>;
}

enum Part<P: Parts> {
    Kept(P::Kept),
    Left(P::Left),
}

/// What reads items keeps all of them.
trait Reader: Iterator {
    type Parts: Parts<Kept = Self::Item>;
}

impl<I: Reader> Filter for I {
    type Parts = <I as Reader>::Parts;
    fn part(&mut self) -> Option<Part<Self::Parts>> {
        match self.next() {
            Some(item) => Some(Part::Kept(item)),
            None => None,
        }
    }
}

/// Keeps what the function says.
struct Map<F: Filter, P: Parts> {
    from: F,
    map: fn(Part<<F as Filter>::Parts>) -> Part<P>,
}

impl<F, P> Iterator for Map<F, P>
where
    F: Filter,
    P: Parts,
{
    type Item = <<Self as Filter>::Parts as Parts>::Kept;

    #[cfg(not(left))]
    fn next(&mut self) -> Option<P::Kept> {
        while let Some(part) = self.part() {
            if let Part::Kept(kept) = part {
                return Some(kept);
            }
        }
        None
    }

    #[cfg(left)]
    fn next(&mut self) -> Option<P::Left> {
        None
    }
}

impl<F, P> Filter for Map<F, P>
where
    F: Filter,
    P: Parts,
{
    type Parts = P;
    fn part(&mut self) -> Option<Part<P>> {
        match self.from.part() {
            Some(part) => Some((self.map)(part)),
            None => None,
        }
    }
}

// Without that impl, there is no such type.
#[cfg(missing)]
struct Lone<P>(P);

#[cfg(missing)]
impl<P: Parts> Iterator for Lone<P> {
    type Item = <<Self as Filter>::Parts as Parts>::Kept;
    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}

struct Numbers(u32);

impl Iterator for Numbers {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0)
    }
}

impl Reader for Numbers {
    type Parts = (u32, ());
}

fn even(part: Part<(u32, ())>) -> Part<(String, u32)> {
    match part {
        Part::Kept(number) if number % 2 == 0 => Part::Kept(format!("{number}!")),
        Part::Kept(number) => Part::Left(number),
        Part::Left(()) => Part::Left(0),
    }
}

fn evens() -> Map<Numbers, (String, u32)> {
    Map {
        from: Numbers(12),
        map: even,
    }
}

fn length(part: Part<(String, u32)>) -> Part<(usize, u32)> {
    match part {
        Part::Kept(text) => Part::Kept(text.len()),
        Part::Left(number) => Part::Left(number + 100),
    }
}

fn main() {
    println!("{:?}", evens().collect::<Vec<String>>());
    let mut lengths = Map {
        from: evens(),
        map: length,
    };
    if let Some(Part::Left(left)) = lengths.part() {
        println!("{left}");
    }
    println!("{:?}", lengths.collect::<Vec<usize>>());
}
