//! `where &'r str: AsSql<Text>` names a lifetime but no type parameter. Within
//! the function `<&'r str as AsSql<Text>>::Sql` stays as written. A program can
//! still compile it once, for the impl says what that type is.
struct Text;

trait AsSql<Kind> {
    type Sql: Show;
    fn as_sql(self) -> Self::Sql;
}
trait Show {
    fn show(&self) -> String;
}

struct Quoted<'r>(&'r str);
impl Show for Quoted<'_> {
    fn show(&self) -> String {
        format!("'{}'", self.0)
    }
}
impl<'r> AsSql<Text> for &'r str {
    type Sql = Quoted<'r>;
    fn as_sql(self) -> Quoted<'r> {
        Quoted(self)
    }
}

/// What a column is assigned, and the values that a statement inserts.
struct Assign<V>(&'static str, V);
struct Values<V>(Vec<&'static str>, V);
trait Insert {
    type Values;
    fn values(self) -> Self::Values;
}
impl<V> Insert for Assign<V> {
    type Values = Values<V>;
    fn values(self) -> Values<V> {
        Values(vec![self.0], self.1)
    }
}
/// The parameters `V` and `W` are what the two equalities give them.
impl<A, B, V, W> Insert for (A, B)
where
    A: Insert<Values = Values<V>>,
    B: Insert<Values = Values<W>>,
{
    type Values = Values<(V, W)>;
    fn values(self) -> Self::Values {
        let (Values(mut names, first), Values(others, second)) = (self.0.values(), self.1.values());
        names.extend(others);
        Values(names, (first, second))
    }
}

/// Such functions are derived for a struct, with a clause for each field.
struct User {
    name: String,
    city: String,
}
type Borrowed<'r> = Assign<<&'r str as AsSql<Text>>::Sql>;
fn user<'r>(user: &'r User) -> <(Borrowed<'r>, Borrowed<'r>) as Insert>::Values
where
    &'r str: AsSql<Text>,
{
    let name = Assign("name", user.name.as_str().as_sql());
    let city = Assign("city", user.city.as_str().as_sql());
    (name, city).values()
}
fn longest<'r>(names: &'r [String]) -> Option<<&'r str as AsSql<Text>>::Sql>
where
    &'r str: AsSql<Text>,
{
    let mut longest = None;
    let mut length = 0;
    for name in names {
        if name.len() > length {
            length = name.len();
            longest = Some(name.as_str().as_sql());
        }
    }
    longest
}

/// The body can't use what only the impl knows of the type.
#[cfg(known)]
fn known<'r>(name: &'r str) -> &'r str
where
    &'r str: AsSql<Text>,
{
    name.as_sql().0
}
#[cfg(unmet)]
fn unmet<'r>(number: &'r u8) -> String
where
    &'r u8: AsSql<Text>,
{
    number.as_sql().show()
}

fn main() {
    let borrowed = User {
        name: "Ada".into(),
        city: "London".into(),
    };
    let Values(names, (name, city)) = user(&borrowed);
    println!("{names:?} {} {}", name.show(), city.show());
    let names = [borrowed.name, borrowed.city];
    println!("{:?}", longest(&names).map(|name| name.show()));
    #[cfg(unmet)]
    println!("{}", unmet(&3));
}
