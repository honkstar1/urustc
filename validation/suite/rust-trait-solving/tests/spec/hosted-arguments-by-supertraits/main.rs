//! `Self::add(..)` doesn't say for which `M` of `Batch<M>` it is. `Batch<M>`
//! asks for `Mutate<M>`, and one clause of the impl says which one that is.

trait Mapping {
    type Key;
    type Store;
}

trait Mutate<M> {
    fn write(&self, key: u32) -> String;
}

trait Batch<M: Mapping>: Mutate<M> {
    fn start(&self, keys: &[u32]) -> Vec<String>;
    fn add(&self, keys: &[u32]) -> Vec<String>;
}

struct Plain<K>(K);
struct Balances;

impl Mapping for Balances {
    type Key = u8;
    type Store = Plain<u8>;
}

impl<K> Mutate<Balances> for Plain<K> {
    fn write(&self, key: u32) -> String {
        format!("balance {key}")
    }
}

/// `M::Store` is `Plain<K>`, so the last clause is one on `Self`.
impl<K, M> Batch<M> for Plain<K>
where
    M: Mapping<Store = Plain<K>>,
    M::Store: Mutate<M>,
{
    fn start(&self, keys: &[u32]) -> Vec<String> {
        println!("start of {}", keys.len());
        Self::add(self, keys)
    }

    fn add(&self, keys: &[u32]) -> Vec<String> {
        keys.iter().map(|&key| self.write(key)).collect()
    }
}

/// With a second clause, either could be meant.
#[cfg(two_clauses)]
mod two_clauses {
    use super::Mutate;

    trait Batch<M>: Mutate<M> {
        fn start();
        fn add();
    }

    struct Plain<N>(N);

    impl<M, N> Batch<M> for Plain<N>
    where
        Self: Mutate<M> + Mutate<N>,
    {
        fn start() {
            Self::add()
        }
        fn add() {}
    }
}

fn main() {
    let store = Plain(0u8);
    println!("{:?}", Batch::<Balances>::start(&store, &[1, 2]));
}
