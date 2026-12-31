//! A caller's clause `S: for<'a> Stores<B::Row<'a>>` answers a call that needs
//! `S: for<'a> Stores<X::Row<'a>>` for an open `X`: it is `B`.

use std::rc::Rc;

trait Batch {
    type Row<'a>
    where
        Self: 'a;
    const NAME: &'static str;
    fn rows(&self) -> Vec<Self::Row<'_>>;
}

struct Words(Vec<String>);

impl Batch for Words {
    type Row<'a> = &'a str;
    const NAME: &'static str = "words";

    fn rows(&self) -> Vec<&str> {
        self.0.iter().map(String::as_str).collect()
    }
}

struct Pairs(Vec<(u8, u8)>);

impl Batch for Pairs {
    type Row<'a> = (&'a u8, &'a u8);
    const NAME: &'static str = "pairs";

    fn rows(&self) -> Vec<(&u8, &u8)> {
        self.0
            .iter()
            .map(|(first, second)| (first, second))
            .collect()
    }
}

trait Stores<R> {
    fn store(&mut self, row: R);
}

struct Total(usize);

impl Stores<&str> for Total {
    fn store(&mut self, row: &str) {
        self.0 += row.len();
    }
}

impl Stores<(&u8, &u8)> for Total {
    fn store(&mut self, (first, second): (&u8, &u8)) {
        self.0 += usize::from(first * second);
    }
}

fn store_all<S, B: Batch>(store: &mut S, batch: &B)
where
    S: for<'a> Stores<B::Row<'a>>,
{
    for row in batch.rows() {
        store.store(row);
    }
}

fn stored_name<S, B: Batch>(_: &S) -> &'static str
where
    S: for<'a> Stores<B::Row<'a>>,
{
    B::NAME
}

/// `&Rc<B>` coerces to `&B`, as soon as the clause has said that it is `B`.
fn store_shared<S, B: Batch>(batch: &Rc<B>, mut store: S) -> S
where
    S: for<'a> Stores<B::Row<'a>>,
{
    store_all(&mut store, batch);
    print!("{}: ", stored_name(&store));
    store
}

#[cfg(other_batch)]
fn store_other<S, B: Batch, C: Batch>(store: &mut S, other: &C)
where
    S: for<'a> Stores<B::Row<'a>>,
{
    store_all(store, other);
}

#[cfg(two_clauses)]
fn one_name<S, B: Batch, C: Batch>(store: &S) -> &'static str
where
    S: for<'a> Stores<B::Row<'a>> + for<'a> Stores<C::Row<'a>>,
{
    stored_name(store)
}

fn main() {
    let words = Rc::new(Words(vec![String::from("one"), String::from("three")]));
    let pairs = Rc::new(Pairs(vec![(2, 3), (4, 5)]));
    println!("{}", store_shared(&words, Total(0)).0);
    println!("{}", store_shared(&pairs, Total(1)).0);
}
