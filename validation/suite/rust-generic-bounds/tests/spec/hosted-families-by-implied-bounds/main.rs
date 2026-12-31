//! `T::Rows<'a>` asks for `T: 'a`. An impl for `&'a T` shows it, as the
//! reference could not exist otherwise, and its associated types may use it.

trait Table {
    type Rows<'a>: Iterator<Item = u8>
    where
        Self: 'a;

    fn rows(&self) -> Self::Rows<'_>;
}

impl Table for Vec<u8> {
    type Rows<'a> = std::iter::Copied<std::slice::Iter<'a, u8>>;

    fn rows(&self) -> Self::Rows<'_> {
        self.iter().copied()
    }
}

/// What a view gives for a list of other rows.
trait View {
    type With<'b>: Iterator<Item = u8>;

    fn with<'b>(&self, more: &'b [u8]) -> Self::With<'b>;
}

/// `T: 'a` holds, whatever `'b` is.
impl<'a, T: Table> View for &'a T {
    type With<'b> = T::Rows<'a>;

    fn with<'b>(&self, _: &'b [u8]) -> T::Rows<'a> {
        (**self).rows()
    }
}

/// The struct asks for it in place of a reference.
struct Window<'a, T: Table> {
    table: &'a T,
    first: usize,
}

impl<'a, T: Table> View for Window<'a, T> {
    type With<'b> =
        std::iter::Chain<std::iter::Skip<T::Rows<'a>>, std::iter::Copied<std::slice::Iter<'b, u8>>>;

    fn with<'b>(&self, more: &'b [u8]) -> Self::With<'b> {
        let rows = self.table.rows().skip(self.first);
        rows.chain(more.iter().copied())
    }
}

/// It shows nothing for `'b`, a lifetime of the associated type.
#[cfg(own_lifetime)]
mod own_lifetime {
    use super::Table;

    trait Lend {
        type Of<'b>;
    }

    impl<'a, T: Table> Lend for Option<&'a T> {
        type Of<'b> = T::Rows<'b>;
    }
}

/// A box of `T` lives as long as `T`, for which nothing is known.
#[cfg(boxed)]
mod boxed {
    use super::Table;

    trait Keep<'a> {
        type Of<'b>;
    }

    impl<'a, T: Table> Keep<'a> for Box<T> {
        type Of<'b> = T::Rows<'a>;
    }
}

/// The rows outlive the view itself.
fn rest<'a>(table: &'a Vec<u8>) -> <&'a Vec<u8> as View>::With<'static> {
    let view = table;
    let mut rows = view.with(&[]);
    rows.next();
    rows
}

fn main() {
    let table = vec![4, 5, 6];
    println!("{:?}", rest(&table).collect::<Vec<_>>());
    let window = Window {
        table: &table,
        first: 2,
    };
    println!("{:?}", window.with(&[7, 8]).collect::<Vec<_>>());
}
