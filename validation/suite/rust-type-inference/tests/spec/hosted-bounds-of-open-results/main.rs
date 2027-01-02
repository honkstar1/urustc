//! `impl Shelf<Slot: Holds<Thing = T>>` says what a slot holds, also while
//! `T` is not known yet.

trait Shelf {
    type Slot;
    fn slot(&self) -> Self::Slot;
}

trait Holds {
    type Thing;
    fn remove(self) -> Self::Thing;
}

struct Box3<T>([T; 3]);

struct First<T>(T);

impl<T: Copy> Shelf for Box3<T> {
    type Slot = First<T>;
    fn slot(&self) -> First<T> {
        First(self.0[0])
    }
}

impl<T> Holds for First<T> {
    type Thing = T;
    fn remove(self) -> T {
        self.0
    }
}

fn shelf<T: Copy>(things: [T; 3]) -> impl Shelf<Slot: Holds<Thing = T>> {
    Box3(things)
}

fn byte(x: u8) -> u8 {
    x
}

// One level deeper.
trait House {
    type Shelf;
    fn shelf(self) -> Self::Shelf;
}

struct Small<T>([T; 3]);

impl<T: Copy> House for Small<T> {
    type Shelf = Box3<T>;
    fn shelf(self) -> Box3<T> {
        Box3(self.0)
    }
}

fn house<T: Copy>(things: [T; 3]) -> impl House<Shelf: Shelf<Slot: Holds<Thing = T>>> {
    Small(things)
}

// A bound without a value for the item, whose trait gives one.
fn numbers<T: Default>(_: T) -> impl IntoIterator<Item = T, IntoIter: Clone>
where
    T: Clone,
{
    vec![T::default(); 2]
}

fn main() {
    // The call's numbers become bytes by what is taken from its result.
    let slot = shelf([7, 8, 9]).slot();
    println!("{}", byte(slot.remove()));
    let thing: u64 = shelf([1 << 40, 0, 0]).slot().remove();
    println!("{thing}");
    println!("{}", byte(house([5, 6, 7]).shelf().slot().remove()));
    let all = numbers(1).into_iter();
    println!("{:?}", all.clone().chain(all).map(byte).collect::<Vec<_>>());
}
