//! A pattern names a variant or a constant of the type that a projection is:
//! `<Self::Table as Table>::Column::Name`.

#[derive(Clone, Copy, PartialEq)]
enum Column {
    Name,
    Age,
}

impl Column {
    const FIRST: Column = Column::Name;
}

trait Table {
    type Column;
    type Length;
}

struct People;

impl Table for People {
    type Column = Column;
    type Length = u8;
}

trait Row {
    type Table: Table;
    fn get(&self, column: <Self::Table as Table>::Column) -> String;
}

struct Person {
    name: &'static str,
    age: u32,
}

impl Row for Person {
    type Table = People;
    fn get(&self, column: <Self::Table as Table>::Column) -> String {
        match column {
            <Self::Table as Table>::Column::Name => self.name.to_string(),
            <<Self as Row>::Table as Table>::Column::Age => self.age.to_string(),
        }
    }
}

/// Behind a reference, in a tuple and beside another pattern.
fn score(columns: &[Column], length: u8) -> u32 {
    let mut sum = 0;
    for column in columns {
        sum += match (column, length) {
            (<People as Table>::Column::Name, <People as Table>::Length::MAX) => 100,
            (<People as Table>::Column::Name | <People as Table>::Column::Age, 0) => 10,
            _ => 1,
        };
        if let <People as Table>::Column::FIRST = *column {
            sum += 1000;
        }
    }
    sum
}

/// The clause says which enum it is.
fn is_age<T: Table<Column = Column>>(column: T::Column) -> bool {
    matches!(column, <T as Table>::Column::Age)
}

#[cfg(missing)]
fn wrong(column: Column) -> bool {
    match column {
        <People as Table>::Column::Age => true,
    }
}

#[cfg(other_type)]
fn wrong(column: Option<Column>) -> bool {
    matches!(column, <People as Table>::Column::Age)
}

/// A variant matches behind a reference, a constant does not.
#[cfg(behind_a_reference)]
fn wrong(length: &u8) -> bool {
    matches!(length, <People as Table>::Length::MAX)
}

/// Nothing is known of `T::Column`.
#[cfg(unknown)]
fn wrong<T: Table>(column: T::Column) -> bool {
    matches!(column, <T as Table>::Column::Age)
}

fn main() {
    let ada = Person {
        name: "Ada",
        age: 36,
    };
    println!("{} {}", ada.get(Column::Name), ada.get(Column::Age));
    let both = [Column::Name, Column::Age];
    println!(
        "{} {} {}",
        score(&both, 255),
        score(&both, 0),
        score(&both, 7)
    );
    println!(
        "{} {}",
        is_age::<People>(both[0]),
        is_age::<People>(both[1])
    );
}
