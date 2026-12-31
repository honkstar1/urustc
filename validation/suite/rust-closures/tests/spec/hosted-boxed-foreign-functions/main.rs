//! A call through a box in a box has the signature of the function inside, with
//! its lifetimes, also if that is an `extern "C"` function.

static LIMITS: [u32; 3] = [10, 20, 30];

extern "C" fn last() -> &'static u32 {
    &LIMITS[2]
}

extern "C" fn same(limit: &u32) -> &u32 {
    limit
}

type Source<'a> = extern "C" fn() -> &'a u32;
type Lookup<'a, K> = extern "C" fn(K) -> &'a u32;

fn read<'a>(source: Box<Box<Source<'a>>>) -> &'a u32 {
    source()
}

fn find<'a, K>(lookup: Box<Box<Lookup<'a, K>>>, key: K) -> &'a u32 {
    lookup(key)
}

#[cfg(outlives_the_key)]
fn find_for_ever<'a, K>(lookup: Box<Box<Lookup<'a, K>>>, key: K) -> &'static u32 {
    lookup(key)
}

fn main() {
    println!("last {}", read(Box::new(Box::new(last))));

    let own = Box::new(7);
    println!("own {}", find(Box::new(Box::new(same)), &*own));

    let above = |limit: &u32| LIMITS.iter().filter(|other| *other > limit).count();
    println!("above {}", above(&own));

    #[cfg(outlives_the_key)]
    {
        let found = find_for_ever(Box::new(Box::new(same)), &*own);
        drop(own);
        println!("freed {found}");
    }
}
