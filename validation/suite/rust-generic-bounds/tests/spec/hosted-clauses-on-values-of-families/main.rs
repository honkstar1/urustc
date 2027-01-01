//! `type Column: for<'x> Column<Value<'x> = Self::Physical<'x>>` makes one type
//! of two names. A clause about either name then holds for the other.
trait Column {
    type Value<'a>
    where
        Self: 'a;
    fn at(&self, row: usize) -> Self::Value<'_>;
}

/// A kind of data: what its values are, and the columns that store them.
trait Kind {
    type Physical<'a>;
    type Column: for<'x> Column<Value<'x> = Self::Physical<'x>> + 'static;
}

/// The clause names the column's value. The body gets one from the column.
fn width<'a, K: Kind>(column: &'a K::Column, rows: usize) -> usize
where
    <K::Column as Column>::Value<'a>: AsRef<[u8]>,
{
    (0..rows).map(|row| column.at(row).as_ref().len()).sum()
}

/// Here the clause says it of the kind's value, for every lifetime.
fn first<K: Kind>(column: &K::Column) -> Option<u8>
where
    for<'x> K::Physical<'x>: AsRef<[u8]>,
{
    column.at(0).as_ref().first().copied()
}

/// A bound on one name lets a value of the other be passed on.
fn same<'a, K: Kind>(value: K::Physical<'a>, column: &'a K::Column) -> bool
where
    <K::Column as Column>::Value<'a>: PartialEq,
{
    value == column.at(1)
}

struct Texts(Vec<String>);
impl Column for Texts {
    type Value<'a> = &'a str;
    fn at(&self, row: usize) -> &str {
        &self.0[row]
    }
}
struct Text;
impl Kind for Text {
    type Physical<'a> = &'a str;
    type Column = Texts;
}

struct Numbers(Vec<u32>);
impl Column for Numbers {
    type Value<'a> = u32;
    fn at(&self, row: usize) -> u32 {
        self.0[row]
    }
}
struct Number;
impl Kind for Number {
    type Physical<'a> = u32;
    type Column = Numbers;
}

#[cfg(unstated)]
fn unstated<'a, K: Kind>(column: &'a K::Column) -> String
where
    <K::Column as Column>::Value<'a>: AsRef<[u8]>,
{
    column.at(0).to_string()
}

fn main() {
    let texts = Texts(vec!["ab".into(), "cde".into()]);
    println!("{} {:?}", width::<Text>(&texts, 2), first::<Text>(&texts));
    let numbers = Numbers(vec![7, 8]);
    println!(
        "{} {}",
        same::<Text>("cde", &texts),
        same::<Number>(7, &numbers)
    );
    #[cfg(no_bytes)]
    println!("{}", width::<Number>(&numbers, 2));
}
