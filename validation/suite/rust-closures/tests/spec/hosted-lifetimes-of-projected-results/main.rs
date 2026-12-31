//! `Fn(usize) -> <Lines<'t> as Iterator>::Item` gives a `&'t str`. The `'t` is
//! found in no type until the associated type is replaced by what it is, and a
//! call must keep it then.

use std::slice::Iter;
use std::str::Lines;

/// By a bound on a type parameter.
fn longest<'t, F>(line: F, count: usize) -> &'t str
where
    F: Fn(usize) -> <Lines<'t> as Iterator>::Item,
{
    let all = (0..count).map(|at| line(at));
    all.max_by_key(|line| line.len()).unwrap_or("none")
}

/// Each call has its own `'x`, so the result lives as long as its input.
fn pick<'t, F>(choose: F, numbers: &'t [u32]) -> &'t u32
where
    F: for<'x> Fn(&'x [u32]) -> <Iter<'x, u32> as Iterator>::Item,
{
    let copy = numbers.to_vec();
    println!("of the copy: {}", choose(&copy));
    choose(numbers)
}

/// A source of rows, whose type a caller states with its lifetime.
trait Source {
    type Row;
    fn row(&self, at: usize) -> Self::Row;
}

struct Table<'t>(&'t str);

impl<'t> Source for Table<'t> {
    type Row = &'t str;
    fn row(&self, at: usize) -> &'t str {
        self.0.split(' ').nth(at).unwrap_or("")
    }
}

/// `S::Row` stands below the binder of an object type and of a pointer type.
struct Reader<'s, S: Source> {
    read: &'s dyn Fn(usize) -> S::Row,
    after: fn(S::Row, usize) -> S::Row,
}

fn read<'t, S: Source<Row = &'t str>>(reader: &Reader<S>) -> &'t str {
    let row = (reader.read)(1);
    (reader.after)(row, 1)
}

#[cfg(parameter)]
fn freed(text: String) -> &'static str {
    fn keep<'t, F: Fn(usize) -> <Lines<'t> as Iterator>::Item>(line: F) -> &'static str {
        line(0)
    }
    keep(|_| text.as_str())
}

#[cfg(local)]
fn freed(text: String) -> u32 {
    fn keep<F>(choose: F, numbers: &[u32]) -> &u32
    where
        F: for<'x> Fn(&'x [u32]) -> <Iter<'x, u32> as Iterator>::Item,
    {
        let copy = numbers.to_vec();
        choose(&copy)
    }
    *keep(|all| &all[0], &[text.len() as u32; 20])
}

#[cfg(object)]
fn freed(text: String) -> &'static str {
    fn keep<'t, S: Source<Row = &'t str>>(_: S, read: &dyn Fn(usize) -> S::Row) -> &'static str {
        read(0)
    }
    keep(Table(&text), &|at| Table(&text).row(at))
}

#[cfg(pointer)]
fn freed(text: String) -> &'static str {
    fn keep<'t, S: Source<Row = &'t str>>(source: S, after: fn(S::Row) -> S::Row) -> &'static str {
        after(source.row(0))
    }
    keep(Table(&text), |row| row)
}

fn main() {
    let text = String::from("a fig\nsome melon\na plum");
    println!("{}", longest(|at| text.lines().nth(at).unwrap_or(""), 3));
    println!("{}", pick(|numbers| &numbers[1], &[3, 4]));
    let table = Table(&text);
    let reader = Reader::<Table> {
        read: &|at| table.row(at),
        after: |row, count| &row[count..],
    };
    println!("{}", read(&reader));
    #[cfg(any(parameter, local, object, pointer))]
    println!("{:?}", freed(text));
}
