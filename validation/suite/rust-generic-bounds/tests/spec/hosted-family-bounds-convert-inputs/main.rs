//! The bound of a family says what its members' methods take: with `type
//! Queue<T>: Push<T>` an `S::Queue<&str>` takes a `&str`, so that a `&String`
//! passed to it is dereferenced.

trait Push<T> {
    fn push(&mut self, item: T);
    fn len(&self) -> usize;
}

trait Store {
    type Queue<T>: Push<T>;
    fn queue<T>(&self) -> Self::Queue<T>;
}

impl<T> Push<T> for Vec<T> {
    fn push(&mut self, item: T) {
        Vec::push(self, item);
    }
    fn len(&self) -> usize {
        Vec::len(self)
    }
}

struct Heap;

impl Store for Heap {
    type Queue<T> = Vec<T>;
    fn queue<T>(&self) -> Vec<T> {
        Vec::new()
    }
}

fn names<'n, S: Store>(queue: &mut S::Queue<&'n str>, name: &'n String, more: &'n Box<str>) {
    queue.push(name);
    queue.push(more);
    Push::push(queue, name);
}

fn tasks<S: Store>(store: &S) -> usize {
    let mut queue: S::Queue<Box<dyn Fn() -> u32>> = store.queue();
    queue.push(Box::new(|| 1));
    let base = 2;
    queue.push(Box::new(move || base + 1));
    queue.len()
}

fn main() {
    let (name, more) = (String::from("name"), Box::from("more"));
    let mut queue = Heap.queue();
    names::<Heap>(&mut queue, &name, &more);
    println!("{queue:?} {}", tasks(&Heap));
}
