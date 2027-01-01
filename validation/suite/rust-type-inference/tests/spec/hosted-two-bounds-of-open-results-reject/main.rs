//! The iterator has two bounds on `Iterator`, one from `IntoIterator` and one
//! from `ExactSizeIterator`. Neither decides what `T` is.

fn empty<T: Default>() -> impl IntoIterator<Item = T, IntoIter: ExactSizeIterator> {
    Some(T::default())
}

fn main() {
    let known = empty::<u8>().into_iter();
    println!("{}", known.len());
    for x in empty() {
        let _: u8 = x;
    }
}
