//! `impl<R, I: Walk<Rest = R>> Steps for Checked<I>` holds at an opaque type
//! `impl Walk<Entry = u8>`, whose bound does not say what `Rest` is: `R` is
//! then that projection itself.

trait Walk {
    type Entry;
    type Rest;
    fn step(&mut self) -> Option<Self::Entry>;
    fn rest(&self) -> Self::Rest;
    fn size(rest: Self::Rest) -> u16;
}

struct Count(u8);

impl Walk for Count {
    type Entry = u8;
    type Rest = u16;
    fn step(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
    fn rest(&self) -> u16 {
        10 * u16::from(self.0)
    }
    fn size(rest: u16) -> u16 {
        rest
    }
}

trait Steps {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

/// Skips the entries after which too little is left.
struct Checked<I>(I, u16);

impl<R, I: Walk<Rest = R>> Steps for Checked<I> {
    type Item = I::Entry;
    fn next(&mut self) -> Option<I::Entry> {
        loop {
            let entry = self.0.step()?;
            let rest: R = self.0.rest();
            if I::size(rest) > self.1 {
                return Some(entry);
            }
        }
    }
}

/// Its second field is an item of `I`, which the impl gives.
struct Peeked<I: Steps> {
    steps: I,
    item: Option<I::Item>,
}

fn peeked<I: Steps>(mut steps: I) -> Peeked<I> {
    let item = steps.next();
    Peeked { steps, item }
}

fn sent<I: Steps<Item = u8>>(mut peeked: Peeked<I>) -> u8
where
    Peeked<I>: Send,
{
    let mut sum = peeked.item.unwrap_or(0);
    while let Some(item) = peeked.steps.next() {
        sum += item;
    }
    sum
}

fn count(n: u8) -> impl Walk<Entry = u8> {
    Count(n)
}

#[cfg(rest_sent)]
struct Rests<I>(I);

#[cfg(rest_sent)]
impl<R, I: Walk<Rest = R>> Steps for Rests<I> {
    type Item = R;
    fn next(&mut self) -> Option<R> {
        Some(self.0.rest())
    }
}

fn main() {
    println!("{}", sent(peeked(Checked(Count(4), 15))));
    println!("{}", sent(peeked(Checked(count(5), 25))));
    #[cfg(rest_sent)]
    {
        fn send<T: Send>(_: T) {}
        send(peeked(Rests(count(5))));
    }
}
