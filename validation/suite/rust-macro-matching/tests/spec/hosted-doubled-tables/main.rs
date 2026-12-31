//! One macro call may write a large table: this one doubles its list with each
//! step and writes 262,144 entries at the end.

macro_rules! doubled {
    ([$($entry:tt)*]) => {
        [$(10 * $entry,)*]
    };
    ([$($entry:tt)*] $step:tt $($later:tt)*) => {
        doubled!([$($entry)* $($entry)*] $($later)*)
    };
}

static NOTES: [u8; 4 << 16] = doubled!([2 3 5 7] 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16);

fn main() {
    println!("{} {:?}", NOTES.len(), &NOTES[NOTES.len() - 5..]);
    println!("{}", NOTES.chunks(4).all(|chunk| chunk == [20, 30, 50, 70]));
}
