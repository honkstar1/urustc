//! What a value of an `impl IntoIterator` type makes is destroyed like a value
//! of an unknown type: its borrow lasts until then, and no longer.

fn bytes(of: &[u8]) -> impl IntoIterator<Item = u8> {
    of.first().copied()
}

fn owned(of: &[u8]) -> impl IntoIterator<Item = u8> + use<> {
    of.first().copied()
}

trait Length {
    type Number: Copy;
    fn length(self) -> Self::Number;
}

impl Length for &[u8] {
    type Number = usize;
    fn length(self) -> usize {
        self.len()
    }
}

fn measured(of: &[u8]) -> impl Length {
    of
}

fn main() {
    let mut list = vec![1, 2];
    {
        let mut iter = bytes(&list).into_iter();
        println!("{:?}", iter.next());
    }
    list.push(3);
    let iter = bytes(&list).into_iter();
    println!("{}", iter.count());
    list.push(4);
    std::mem::forget(bytes(&list).into_iter());
    list.push(5);

    // A `Copy` type is never destroyed, and this one holds no borrow.
    let _length = measured(&list).length();
    let _iter = owned(&list).into_iter();
    list.push(6);
    println!("{list:?}");
}
