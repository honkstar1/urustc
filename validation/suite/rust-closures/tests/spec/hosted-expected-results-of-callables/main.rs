//! The type expected of a call's result says what the arguments of an `impl Fn`
//! coerce to, as it does for a function. It says nothing of a closure's.

struct Coin(u32);

fn tagged<I>(tag: u8) -> impl Fn(I) -> (I, u8) {
    move |input| (input, tag)
}

fn main() {
    let coin = &Coin(5);

    // `&coin` is a `&&Coin`, and `&next` a reference to a closure.
    let (same, tag): (&Coin, u8) = tagged(1)(&coin);
    println!("{} {tag}", same.0);
    let next = || coin.0 + 1;
    let (read, tag): (&dyn Fn() -> u32, u8) = tagged(2)(&next);
    println!("{} {tag}", read());

    #[cfg(closure_argument)]
    {
        let (same, tag): (&Coin, u8) = (|coin| (coin, 3))(&coin);
        println!("{} {tag}", same.0);
    }
}
