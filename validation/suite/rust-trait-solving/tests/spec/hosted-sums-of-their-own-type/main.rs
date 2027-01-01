//! `F: Join<Output = F>` makes the unknown result of a call the value of a
//! projection of itself. The caller's bound `T: Gives<F>` decides it.

/// A sum that two parts give, as `std::ops::Add`.
trait Join<R = Self> {
    type Output;
    fn join(self, right: R) -> Self::Output;
}

impl Join for u32 {
    type Output = u32;
    fn join(self, right: u32) -> u32 {
        self + right
    }
}

impl Join for String {
    type Output = String;
    fn join(self, right: String) -> String {
        self + &right
    }
}

/// What gives a value to add, perhaps of several types.
trait Gives<F> {
    fn give(&self) -> F;
}

impl Gives<u32> for u8 {
    fn give(&self) -> u32 {
        u32::from(*self)
    }
}

impl Gives<String> for u8 {
    fn give(&self) -> String {
        format!("<{self}>")
    }
}

impl<F, T: Gives<F>> Gives<F> for [T; 2]
where
    F: Join<Output = F>,
{
    fn give(&self) -> F {
        self[0].give().join(self[1].give())
    }
}

fn one<T, F>(from: &T) -> F
where
    T: Gives<F>,
    F: Join<Output = F>,
{
    from.give()
}

fn twice<T, F>(from: &T) -> F
where
    T: Gives<F>,
    F: Join<Output = F>,
{
    one(from).join(one(from))
}

/// The halves are added first, down to two elements.
fn halves<T, F>(all: &[T]) -> F
where
    [T; 2]: Gives<F>,
    F: Join<Output = F>,
{
    if let Ok(pair) = <&[T; 2]>::try_from(all) {
        return pair.give();
    }
    let (left, right) = all.split_at(all.len() / 2);
    let left = halves(left);
    left.join(halves(right))
}

/// Two bounds of `T` leave open which sum is meant.
#[cfg(two_sums)]
fn either<T, F, G>(from: &T) -> usize
where
    T: Gives<F> + Gives<G>,
    F: Join<Output = F>,
    G: Join<Output = G>,
{
    size_of_val(&one(from).join(one(from)))
}

fn main() {
    println!("{} {}", twice::<_, u32>(&4), twice::<_, String>(&[1, 2]));
    let all = [1, 2, 3, 4, 5, 6, 7, 8];
    println!("{} {}", halves::<_, u32>(&all), halves::<_, String>(&all));
}
