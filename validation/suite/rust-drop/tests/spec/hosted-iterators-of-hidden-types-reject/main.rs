//! `_iter` is destroyed at the end of `main`. Nobody but `bytes` knows that
//! nothing happens then.

fn bytes(of: &[u8]) -> impl IntoIterator<Item = u8> {
    of.first().copied()
}

fn main() {
    let mut list = vec![1, 2];
    let _iter = bytes(&list).into_iter();
    list.push(3);
}
