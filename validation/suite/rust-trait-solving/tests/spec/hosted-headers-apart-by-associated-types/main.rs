//! `impl<T: Simplify> Print for T where T::Plain: Show` leaves room for an
//! implementation for `List<T>`: the plain form of every list is an `Items<T>`,
//! and nothing implements `Show` for that.

trait Simplify {
    type Plain;
    fn simplify(self) -> Self::Plain;
}

trait Show {
    fn show(&self) -> String;
}

trait Print {
    fn print(self) -> String;
}

impl<T: Simplify> Print for T
where
    T::Plain: Show,
{
    fn print(self) -> String {
        self.simplify().show()
    }
}

struct Digits(Vec<u8>);

impl Show for Digits {
    fn show(&self) -> String {
        self.0
            .iter()
            .map(|digit| char::from(b'0' + digit))
            .collect()
    }
}

struct Number(u8);

impl Simplify for Number {
    type Plain = Digits;

    fn simplify(self) -> Digits {
        Digits(vec![self.0 / 10, self.0 % 10])
    }
}

struct Items<T>(Vec<T>);

#[cfg(items_show)]
impl<T: Show> Show for Items<T> {
    fn show(&self) -> String {
        self.0.iter().map(T::show).collect()
    }
}

struct List<T>(Vec<T>);

impl<T> Simplify for List<T> {
    type Plain = Items<T>;

    fn simplify(self) -> Items<T> {
        Items(self.0)
    }
}

impl<T: Print> Print for List<T> {
    fn print(self) -> String {
        let items: Vec<String> = self.simplify().0.into_iter().map(T::print).collect();
        format!("[{}]", items.join(" "))
    }
}

/// Its plain form is that of its content.
struct Quoted<T>(T);

impl<T: Simplify> Simplify for Quoted<T> {
    type Plain = T::Plain;

    fn simplify(self) -> T::Plain {
        self.0.simplify()
    }
}

impl<T> Print for Quoted<List<T>> {
    fn print(self) -> String {
        format!("'{} items'", self.0.0.len())
    }
}

#[cfg(any_content)]
impl<T: Print> Print for Quoted<Option<T>> {
    fn print(self) -> String {
        self.0.map_or(String::new(), T::print)
    }
}

#[cfg(any_content)]
impl<T> Simplify for Option<T> {
    type Plain = T;

    fn simplify(self) -> T {
        self.unwrap()
    }
}

fn main() {
    println!("{} {}", Number(7).print(), Quoted(Number(42)).print());
    let lists = List(vec![List(vec![Number(1), Number(23)]), List(vec![])]);
    println!("{}", lists.print());
    println!("{}", Quoted(List(vec![Number(5)])).print());
}
