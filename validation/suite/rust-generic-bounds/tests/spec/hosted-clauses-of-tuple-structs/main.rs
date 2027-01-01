//! A clause of a tuple struct follows its fields, and may name types that need
//! the struct's own bounds. Both hold for the constructor.
use std::marker::PhantomData;

trait Component {
    type State;
}

/// Only a `Component` has a state to keep.
struct Kept<C: Component>(Option<C::State>);
struct Screen<C: Component>(Kept<C>, u32);

/// `Screen<C>` is no type without `C: Component`, which stands before it.
struct View<'a, C: Component>(&'a mut Kept<C>)
where
    Screen<C>: 'a;
struct Title<'a, C: Component>(&'a str, PhantomData<C>)
where
    Screen<C>: Sized + 'a,
    Kept<C>: 'a;

impl<C: Component> Screen<C> {
    fn view<'a>(&'a mut self) -> View<'a, C> {
        self.1 += 1;
        View(&mut self.0)
    }
    /// The constructor is a function like any other.
    fn titles<'a>(&self, names: [&'a str; 2]) -> [Title<'a, C>; 2] {
        let new: fn(&'a str, PhantomData<C>) -> Title<'a, C> = Title;
        names.map(|name| new(name, PhantomData))
    }
}

struct Counter;
impl Component for Counter {
    type State = u64;
}

#[cfg(unbounded)]
struct Loose<'a, C>(&'a C)
where
    Screen<C>: 'a;

/// What the clause asks for is asked of each use of the constructor.
struct Lasting<'a, T>(&'a T)
where
    T: 'static;
#[cfg(short)]
fn short<'a>(name: &'a &'a str) -> usize {
    Lasting(name).0.len()
}

fn main() {
    let mut screen = Screen::<Counter>(Kept(Some(3)), 0);
    if let Some(state) = &mut screen.view().0.0 {
        *state += 1;
    }
    let last = screen.view().0.0.take();
    let titles = screen.titles(["left", "right"]);
    println!("{last:?} {} {} {}", screen.1, titles[0].0, titles[1].0);
    println!("{}", Lasting(&"name").0);
}
