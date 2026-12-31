/// The table of each function has the path `table::WEIGHTS` in that function.
pub fn checksum(digits: &[u32]) -> u32 {
    mod table {
        pub static WEIGHTS: [u32; 3] = [2, 3, 5];
    }
    let weighted = digits.iter().zip(table::WEIGHTS.iter().cycle());
    weighted.map(|(digit, weight)| digit * weight).sum()
}

pub fn parity(digits: &[u32]) -> u32 {
    mod table {
        pub static WEIGHTS: [u32; 2] = [1, 7];
    }
    let weighted = digits.iter().zip(table::WEIGHTS.iter().cycle());
    weighted.map(|(digit, weight)| digit * weight).sum()
}

pub mod table {
    pub static WEIGHTS: [u32; 1] = [1];
}

pub fn names() -> [&'static str; 2] {
    mod table {
        pub struct Row;

        pub mod inner {
            pub struct Cell;
        }
    }
    use std::any::type_name;
    [type_name::<table::Row>(), type_name::<table::inner::Cell>()]
}
