//! A signature may apply a family to another associated type, as in
//! `Ref<'static, Self::Target>`. Where it is used, the clause of the family,
//! `Target: 'static`, is asked of what an equality says `Target` is.

use std::rc::Rc;

trait Storage {
    type Ref<'a, T: 'a>;
    fn get<'a, T>(guard: &'a Self::Ref<'_, T>) -> &'a T;
}

struct Counted;

impl Storage for Counted {
    type Ref<'a, T: 'a> = Rc<T>;
    fn get<'a, T>(guard: &'a Rc<T>) -> &'a T {
        guard
    }
}

type Guard<'a, R> = <<R as Readable>::Storage as Storage>::Ref<'a, <R as Readable>::Target>;

trait Readable {
    type Target;
    type Storage: Storage;

    fn forever(&self) -> Guard<'static, Self>
    where
        Self::Target: 'static;

    fn beside<'a>(&self, other: &'a Self::Target) -> Guard<'a, Self>;
}

struct Signal(Rc<Vec<u8>>);

impl Readable for Signal {
    type Target = Vec<u8>;
    type Storage = Counted;

    fn forever(&self) -> Rc<Vec<u8>> {
        self.0.clone()
    }

    fn beside<'a>(&self, _: &'a Vec<u8>) -> Rc<Vec<u8>> {
        self.0.clone()
    }
}

/// `Target` is `Vec<V>`, which is `'static` as `V` is.
fn first<R, V: Copy + 'static>(source: R) -> V
where
    R: Readable<Target = Vec<V>>,
{
    R::Storage::get(&source.forever())[0]
}

/// The method becomes a function pointer.
fn through_pointers<R>(source: &R) -> (usize, usize)
where
    R: Readable<Target = Vec<u8>>,
{
    let forever: fn(&R) -> Guard<'static, R> = R::forever;
    let beside = R::beside;
    let other = vec![1];
    let guard = beside(source, &other);
    (
        R::Storage::get(&forever(source)).len(),
        R::Storage::get(&guard).len(),
    )
}

#[cfg(no_clause)]
fn last<R, V: Copy>(source: R) -> V
where
    R: Readable<Target = Vec<V>>,
{
    R::Storage::get(&source.forever())[0]
}

#[cfg(borrowed)]
fn borrowed<'x, R>(source: &R)
where
    R: Readable<Target = &'x str>,
{
    source.forever();
}

#[cfg(pointer)]
fn pointer<'x, R>(source: &R)
where
    R: Readable<Target = &'x str>,
{
    let forever = R::forever;
    forever(source);
}

fn main() {
    let signal = Signal(Rc::new(vec![7, 8, 9]));
    println!("{:?}", through_pointers(&signal));
    println!("{}", first(signal));
}
