//! Edition 2021 reserves `async`, but not `gen`.

pub struct Counter {
    pub gen: u32,
}

#[macro_export]
macro_rules! numbered {
    ($($value:expr),*) => {{
        let mut gen = $crate::Counter { gen: 0 };
        vec![$({
            gen.gen += 1;
            format!("{}: {}", gen.gen, $value)
        }),*]
    }};
}
