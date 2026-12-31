//! `..Self::EMPTY` in a `const fn` drops the fields of `EMPTY` that it does
//! not take. That is fine if the constant's value has nothing to drop, though
//! its type has. The constant can be one of an inherent impl.

#[derive(Debug)]
struct Cell {
    text: Option<String>,
    width: u8,
}

const WIDE: Cell = Cell {
    text: None,
    width: 2,
};

impl Cell {
    const EMPTY: Self = Cell {
        text: None,
        width: 1,
    };

    const fn new(text: Option<String>) -> Self {
        Cell {
            text,
            ..Self::EMPTY
        }
    }

    const fn wide(text: Option<String>) -> Self {
        Cell { text, ..WIDE }
    }

    /// The whole value is dropped here, and another part of one.
    const fn widths() -> u8 {
        let empty = Self::EMPTY;
        empty.width + Cell::EMPTY.width
    }
}

/// The arguments of the impl make no difference.
struct Row<T, const N: usize> {
    cells: [Option<T>; N],
    height: u16,
}

impl<T, const N: usize> Row<T, N> {
    const EMPTY: Self = Row {
        cells: [const { None }; N],
        height: 1,
    };

    const fn new(cells: [Option<T>; N]) -> Self {
        Row {
            cells,
            ..Self::EMPTY
        }
    }
}

#[cfg(value_needs_drop)]
impl Cell {
    const TEXT: Self = Cell {
        text: Some(String::new()),
        width: 0,
    };

    const fn wrong(text: Option<String>) -> Self {
        Cell { text, ..Self::TEXT }
    }
}

#[cfg(whole_value)]
impl Cell {
    const TEXT: Self = Cell {
        text: Some(String::new()),
        width: 0,
    };

    const fn wrong() -> u8 {
        let text = Self::TEXT;
        text.width
    }
}

/// An implementation of the trait can give any value.
#[cfg(trait_constant)]
trait Empty: Sized {
    const EMPTY: Option<Self>;
}

#[cfg(trait_constant)]
const fn wrong<T: Empty>() {
    let _empty = T::EMPTY;
}

fn main() {
    const NONE: Cell = Cell::new(None);
    let text = Cell::new(Some("a".to_string())).text;
    println!("{NONE:?} {text:?}");
    println!("{:?} {}", Cell::wide(None), Cell::widths());
    let row = Row::new([Some("b".to_string()), None]);
    println!("{:?} {}", row.cells, row.height);
}
