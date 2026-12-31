//! What a trait declares of `Row<'a>` also decides the other declared bounds:
//! if every row's key is `Self::Key`, an index that finds the keys of rows
//! finds `Self::Key`.

trait Keyed {
    type Key;
    fn key(&self) -> Self::Key;
}

trait Finds<K> {
    fn find(&self, key: K) -> Option<usize>;
}

trait Table: 'static {
    type Key: Copy;
    #[cfg(not(no_equality))]
    type Row<'a>: Keyed<Key = Self::Key>
    where
        Self: 'a;
    #[cfg(no_equality)]
    type Row<'a>: Keyed
    where
        Self: 'a;
    type Index: for<'a> Finds<<Self::Row<'a> as Keyed>::Key>;

    fn row(&self, at: usize) -> Self::Row<'_>;
    fn index(&self) -> Self::Index;
}

fn look_up<X: Finds<K>, K>(index: &X, key: K) -> Option<usize> {
    index.find(key)
}

fn find<T: Table>(table: &T, key: T::Key) -> Option<usize> {
    look_up(&table.index(), key)
}

#[cfg(other_key)]
fn find_byte<T: Table>(table: &T, key: u8) -> Option<usize> {
    look_up(&table.index(), key)
}

fn is_first<T: Table>(table: &T, at: usize) -> bool {
    let row = table.row(at);
    table.index().find(row.key()) == Some(at)
}

struct Ages(Vec<(u32, String)>);

struct Age<'a>(&'a (u32, String));

impl Keyed for Age<'_> {
    type Key = u32;

    fn key(&self) -> u32 {
        self.0.0
    }
}

struct Column(Vec<u32>);

impl Finds<u32> for Column {
    fn find(&self, key: u32) -> Option<usize> {
        self.0.iter().position(|&own| own == key)
    }
}

impl Table for Ages {
    type Key = u32;
    type Row<'a> = Age<'a>;
    type Index = Column;

    fn row(&self, at: usize) -> Age<'_> {
        Age(&self.0[at])
    }

    fn index(&self) -> Column {
        Column(self.0.iter().map(|row| row.0).collect())
    }
}

fn main() {
    let names = ["Ada", "Bo", "Cy"].map(String::from);
    let ages = Ages([30, 41, 30].into_iter().zip(names).collect());
    println!("{:?} {:?}", find(&ages, 41), find(&ages, 42));
    println!("{} {}", is_first(&ages, 0), is_first(&ages, 2));
    println!("{}", ages.row(1).0.1);
}
