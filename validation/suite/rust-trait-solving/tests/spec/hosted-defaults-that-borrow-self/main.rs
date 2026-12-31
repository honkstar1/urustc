//! `View<'row>` stands for `View<'row, &'row Self>`. Under a bound for all
//! lifetimes, the default has each of them in turn.

trait View<'row, Of = &'row Self> {
    type Cells;
}

impl<'row> View<'row> for [u8] {
    type Cells = std::slice::Iter<'row, u8>;
}

trait Matrix {
    type Row: ?Sized + for<'row> View<'row>;
    fn skip<'row>(cells: &mut <Self::Row as View<'row>>::Cells);
}

struct Dense;

impl Matrix for Dense {
    type Row = [u8];
    fn skip<'row>(cells: &mut <[u8] as View<'row>>::Cells) {
        cells.next();
    }
}

fn skip_two<'row, M: Matrix>(cells: &mut <M::Row as View<'row>>::Cells) {
    M::skip(cells);
    M::skip(cells);
}

fn main() {
    let row = [3, 4, 5, 6];
    let mut cells = row.iter();
    Dense::skip(&mut cells);
    skip_two::<Dense>(&mut cells);
    println!("{:?}", cells.as_slice());
}
