//! `[T::DEFAULT; N]` evaluates a constant for each element, so the type need
//! not be `Copy`. Only type checking finds out that the path names one.

trait Filled {
    const VALUE: Self;
}

impl Filled for String {
    const VALUE: String = String::new();
}

impl<T> Filled for Option<T> {
    const VALUE: Self = None;
}

impl<T: Filled, const N: usize> Filled for [T; N] {
    const VALUE: Self = [<T as Filled>::VALUE; N];
}

struct Pool<T>(Vec<T>);

impl<T: Filled> Pool<T> {
    const SLOT: Option<T> = Some(T::VALUE);

    fn slots() -> [Option<T>; 3] {
        [Self::SLOT; 3]
    }

    fn pairs<const N: usize>(self) -> [(usize, [T; 2]); N] {
        let pair = [(T::VALUE); _];
        let mut pairs = [const { (0, [<T>::VALUE; 2]) }; N];
        pairs[0] = (self.0.len(), pair);
        pairs
    }

    #[cfg(in_a_block)]
    fn block() -> [T; 2] {
        [{ T::VALUE }; 2]
    }

    #[cfg(a_call)]
    fn call() -> [T; 2]
    where
        T: Default,
    {
        [T::default(); 2]
    }
}

fn main() {
    let mut slots = Pool::<String>::slots();
    slots[1].get_or_insert_default().push_str("second");
    slots[2] = None;
    println!("{slots:?}");

    let mut pairs = Pool(vec![String::from("x")]).pairs::<2>();
    pairs[0].1[1].push('y');
    println!("{pairs:?}");

    let grid = <[[Option<Box<u8>>; 2]; 2]>::VALUE;
    println!("{grid:?}");
}
