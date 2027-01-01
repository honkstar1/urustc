//! A blanket impl applies to an `impl Trait` type and decides its associated
//! types. What the type promises then answers the bounds on them.
trait Walk {
    type Step;
    fn step(&mut self) -> Option<Self::Step>;
}

/// As `IntoIterator` is for iterators: whatever walks turns into itself.
trait IntoWalk {
    type Step;
    type Walk: Walk<Step = Self::Step>;
    fn walk(self) -> Self::Walk;
}
impl<W: Walk> IntoWalk for W {
    type Step = W::Step;
    type Walk = W;
    fn walk(self) -> W {
        self
    }
}

#[derive(Clone)]
struct Down<'a>(&'a [u8]);
impl<'a> Walk for Down<'a> {
    type Step = &'a u8;
    fn step(&mut self) -> Option<&'a u8> {
        let (last, rest) = self.0.split_last()?;
        self.0 = rest;
        Some(last)
    }
}

fn down(bytes: &[u8]) -> impl Walk<Step = &u8> + Clone {
    Down(bytes)
}
#[cfg(unpromised)]
fn silent(bytes: &[u8]) -> impl Walk<Step = &u8> {
    Down(bytes)
}

/// Walks twice, which needs a copy of the walk.
fn twice<W: IntoWalk>(walk: W) -> Vec<W::Step>
where
    W::Walk: Clone,
{
    let first = walk.walk();
    let mut steps = Vec::new();
    for mut round in [first.clone(), first] {
        while let Some(step) = round.step() {
            steps.push(step);
        }
    }
    steps
}

/// The same with the library's traits.
fn evens(bytes: &[u8]) -> impl Iterator<Item = u8> + Clone {
    bytes.iter().copied().step_by(2)
}
fn first_and_last<I: IntoIterator>(items: I) -> Option<(I::Item, I::Item)>
where
    I::IntoIter: Clone + DoubleEndedIterator,
{
    let mut items = items.into_iter();
    Some((items.clone().next()?, items.next_back()?))
}
fn letters(text: &str) -> impl DoubleEndedIterator<Item = char> + Clone {
    text.chars()
}
fn count<I: IntoIterator<IntoIter: Clone>>(items: I) -> usize {
    items.into_iter().clone().count()
}

fn main() {
    let bytes = [3, 1, 4, 1, 5];
    println!("{:?}", twice(down(&bytes[2..])));
    println!(
        "{} {:?}",
        count(evens(&bytes)),
        first_and_last(letters("walk"))
    );
    #[cfg(unpromised)]
    println!("{:?}", twice(silent(&bytes)));
    #[cfg(one_way)]
    println!("{:?}", first_and_last(evens(&bytes)));
}
