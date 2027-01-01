//! An impl's header may name `W<T::Entity>` if only the impl's own clause
//! says that `T::Entity` is sized, such as `T: Handle<Entity: Sized>`.

trait Handle {
    /// What the handle stands for, perhaps a `str`.
    type Entity: ?Sized;
    fn index(&self) -> usize;
}

struct Number(usize);

impl Handle for Number {
    type Entity = u32;
    fn index(&self) -> usize {
        self.0
    }
}

struct Word(usize);

impl Handle for Word {
    type Entity = str;
    fn index(&self) -> usize {
        self.0
    }
}

/// Entities in a row, each of the same size.
struct Arena<E>(Vec<E>);

/// What finds the entity of a handle.
trait Resolve<T: Handle> {
    fn resolve(&self, handle: &T) -> Option<&T::Entity>;
}

impl<T> Resolve<T> for Arena<T::Entity>
where
    T: Handle<Entity: Sized>,
{
    fn resolve(&self, handle: &T) -> Option<&T::Entity> {
        self.0.get(handle.index())
    }
}

/// One text for all words.
struct Text(&'static str);

impl Resolve<Word> for Text {
    fn resolve(&self, handle: &Word) -> Option<&str> {
        self.0.split(' ').nth(handle.index())
    }
}

struct Keyed<T, E>(T, E);

/// `Clone` implies `Sized`.
impl<T: Handle<Entity: Clone>> Keyed<T, T::Entity> {
    fn entity(&self) -> (usize, T::Entity) {
        (self.0.index(), self.1.clone())
    }
}

#[cfg(unsized_entity)]
impl<T: Handle> Keyed<T, T::Entity> {
    fn handle(&self) -> usize {
        self.0.index()
    }
}

fn main() {
    let arena = Arena(vec![10u32, 20]);
    println!("{:?}", arena.resolve(&Number(1)));
    println!("{:?}", arena.resolve(&Number(2)));
    println!("{:?}", Text("one two").resolve(&Word(1)));
    println!("{:?}", Keyed(Number(3), 30).entity());
}
