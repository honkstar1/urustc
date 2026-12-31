//! `I::Out` of a `Pick<'a, T>` means something only if the trait's own clause
//! `T: 'a` holds. So a function with that result may assume it. And what a trait
//! says of its parameters holds for the bounds of its associated types too.

trait Pick<'a, T>
where
    T: 'a,
{
    type Out;
    fn pick(self, list: &'a mut [T]) -> Self::Out;
}

impl<'a, T: 'a> Pick<'a, T> for usize {
    type Out = &'a mut T;
    fn pick(self, list: &'a mut [T]) -> &'a mut T {
        &mut list[self]
    }
}

impl<'a, T: 'a> Pick<'a, T> for (usize, usize) {
    type Out = (&'a T, &'a T);
    fn pick(self, list: &'a mut [T]) -> (&'a T, &'a T) {
        (&list[self.0], &list[self.1])
    }
}

trait Store {
    type Item;
    fn items(&mut self) -> &mut [Self::Item];
}

impl<T> Store for Vec<T> {
    type Item = T;
    fn items(&mut self) -> &mut [T] {
        self
    }
}

struct Table<S>(S);

impl<T, S: Store<Item = T>> Table<S> {
    /// `T: 'a` is written nowhere. `&'a mut self` only says it of `S`.
    fn get<'a, I>(&'a mut self, at: I) -> I::Out
    where
        I: Pick<'a, T>,
    {
        at.pick(self.0.items())
    }

    #[cfg(no_result)]
    fn touch<'a, I>(&'a mut self, at: I)
    where
        I: Pick<'a, T>,
    {
        at.pick(self.0.items());
    }
}

trait Content: AsRef<str> + 'static {}

impl Content for String {}

/// `&'l C` needs `C: 'l`, for every `'l`. `Content` is `'static`.
trait Lines<C: Content> {
    type Line<'l>: Iterator<Item = &'l C>
    where
        Self: 'l;
    fn line(&self, at: usize) -> Self::Line<'_>;
}

impl<C: Content> Lines<C> for Vec<Vec<C>> {
    type Line<'l> = std::slice::Iter<'l, C>;
    fn line(&self, at: usize) -> Self::Line<'_> {
        self[at].iter()
    }
}

#[cfg(short_content)]
trait Words<C: AsRef<str>> {
    type Line<'l>: Iterator<Item = &'l C>
    where
        Self: 'l;
}

fn main() {
    let mut table = Table(vec![1, 2, 3]);
    *table.get(1) += 10;
    let (first, second) = table.get((1, 2));
    println!("{first} {second}");

    let page = vec![vec!["a".to_string(), "line".to_string()], Vec::new()];
    for at in 0..2 {
        let words: Vec<&str> = page.line(at).map(AsRef::as_ref).collect();
        println!("{words:?}");
    }
}
