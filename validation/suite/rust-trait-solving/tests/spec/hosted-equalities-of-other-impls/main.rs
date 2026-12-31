//! An implementation can require that the result of another application of
//! its own trait is some `F`. That says what `F` is only where the other
//! clauses may hold. Followed for any type, it has no end.

struct Users;
struct Selection<T, F>(T, F);
struct Is<K>(K);

trait HasTable {
    type Table;
}

trait Record: HasTable {
    type Key;
    fn key(self) -> Self::Key;
}

trait Find<K> {
    type Found;
    fn find(self, key: K) -> Self::Found;
}

/// What an update changes: a table and a filter.
trait Target: HasTable {
    type Filter;
    fn filter(self) -> Self::Filter;
}

impl HasTable for Users {
    type Table = Users;
}

impl<T: HasTable, F> HasTable for Selection<T, F> {
    type Table = T::Table;
}

impl<K> Find<K> for Users {
    type Found = Selection<Users, Is<K>>;
    fn find(self, key: K) -> Self::Found {
        Selection(self, Is(key))
    }
}

/// A record stands for the row with its key. `Selection<Users, Is<u16>>`
/// has a table too, but it is no `Record`.
impl<R, T, F> Target for R
where
    R: Record<Table = T>,
    T: Find<R::Key> + Default,
    <T as Find<R::Key>>::Found: HasTable<Table = T> + Target<Filter = F>,
{
    type Filter = F;
    fn filter(self) -> F {
        T::default().find(self.key()).filter()
    }
}

impl<T: HasTable, F> Target for Selection<T, F> {
    type Filter = F;
    fn filter(self) -> F {
        self.1
    }
}

impl Default for Users {
    fn default() -> Users {
        Users
    }
}

struct User {
    id: u16,
}

impl HasTable for User {
    type Table = Users;
}

impl Record for User {
    type Key = u16;
    fn key(self) -> u16 {
        self.id
    }
}

/// `Users` has a table and finds rows, but is no `Record`.
#[cfg(no_record)]
fn filter_all(_: <Users as Target>::Filter) {}

trait Update {
    type Filter;
}

impl Update for Users {
    type Filter = <Selection<Users, Is<u8>> as Target>::Filter;
}

fn main() {
    let filter: <Users as Update>::Filter = Users.find(7).filter();
    println!("selection: {}", filter.0);
    let filter: Is<u16> = User { id: 500 }.filter();
    println!("record: {}", filter.0);
}
