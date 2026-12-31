//! An array length may cast a variant of an enum that is declared further down.
//! The cast needs the enum's variants, and that no `Drop` impl turns up for it.

static FIRST: [u8; Level::of(false) as usize] = [1; 5];
static SECOND: [u8; levels()] = [2; levels()];

const fn levels() -> usize {
    let top = Level::Top;
    top as usize - Level::Low as usize + 1
}

struct Table {
    rows: [u16; levels()],
    columns: [u16; Level::of(true) as usize],
}

enum Level {
    Low = 4,
    High,
    Top,
}

impl Level {
    const fn of(low: bool) -> Level {
        if low { Level::Low } else { Level::High }
    }
}

/// A value with a destructor can't be cast.
#[cfg(destructor)]
impl Drop for Level {
    fn drop(&mut self) {}
}

fn main() {
    let table = Table {
        rows: [7; 3],
        columns: [8; 4],
    };
    println!("{FIRST:?} {SECOND:?}");
    println!("{:?} {:?}", table.rows, table.columns);
    println!("{}", Level::of(false) as u8);
}
