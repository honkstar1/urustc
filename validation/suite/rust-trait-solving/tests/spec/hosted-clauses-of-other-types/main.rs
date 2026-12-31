//! A clause says nothing of a type that is built otherwise. `I: Iterator` is
//! none about `Rows<I, I::Item>`, so the impl for all iterators does not
//! concern that type within its own impl.

use std::vec::IntoIter;

/// Rows of cells.
trait Table {
    type Cell;
    type Row: IntoIterator<Item = Self::Cell>;
    fn rows(self) -> Vec<Self::Row>;
}

impl<T> Table for T
where
    T: IntoIterator,
    T::Item: IntoIterator,
{
    type Cell = <T::Item as IntoIterator>::Item;
    type Row = T::Item;
    fn rows(self) -> Vec<T::Item> {
        self.into_iter().collect()
    }
}

/// Some rows were read ahead.
struct Rows<I, T> {
    ahead: Vec<T>,
    rest: I,
}

impl<I> Table for Rows<I, I::Item>
where
    I: Iterator,
    I::Item: IntoIterator,
{
    type Cell = <I::Item as IntoIterator>::Item;
    type Row = Buffered<<I::Item as IntoIterator>::IntoIter, Self::Cell>;
    fn rows(self) -> Vec<Self::Row> {
        let mut rows = Vec::new();
        for row in self.ahead {
            let cells: Vec<_> = row.into_iter().collect();
            rows.push(Buffered::Cells(cells.into_iter()));
        }
        for row in self.rest {
            rows.push(Buffered::Row(row.into_iter()));
        }
        rows
    }
}

enum Buffered<I, T> {
    Cells(IntoIter<T>),
    Row(I),
}

impl<I: Iterator> Iterator for Buffered<I, I::Item> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        match self {
            Buffered::Cells(cells) => cells.next(),
            Buffered::Row(row) => row.next(),
        }
    }
}

fn widths<T: Table>(table: T) -> Vec<usize> {
    let mut widths = Vec::new();
    for row in table.rows() {
        widths.push(row.into_iter().count());
    }
    widths
}

/// The impl for `Rows` decides what `Cell` is here.
fn first_cell<I>(rows: Rows<I, I::Item>) -> Option<<Rows<I, I::Item> as Table>::Cell>
where
    I: Iterator,
    I::Item: IntoIterator,
{
    for row in rows.ahead {
        return row.into_iter().next();
    }
    None
}

// An iterator `Rows` would have both impls.
#[cfg(overlap)]
impl<I: Iterator> Iterator for Rows<I, I::Item> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        self.ahead.pop()
    }
}

fn read() -> Rows<IntoIter<Vec<u8>>, Vec<u8>> {
    Rows {
        ahead: vec![vec![1, 2, 3]],
        rest: vec![vec![4], vec![]].into_iter(),
    }
}

fn main() {
    println!("{:?}", widths(vec![vec!['a'], vec!['b', 'c']]));
    println!("{:?} {:?}", widths(read()), first_cell(read()));
}
