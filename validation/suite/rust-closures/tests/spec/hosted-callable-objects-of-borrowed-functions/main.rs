//! A callable object can be made of a function, of a pointer to one and of
//! any reference to these, which its calls have to follow.

fn consume(call: Box<dyn FnOnce(u32) -> String + '_>) -> String {
    call(3)
}

fn share(call: &dyn Fn(u32) -> String) -> String {
    call(4)
}

fn large([a, b, c, d]: [u64; 4], more: u64) -> [u64; 4] {
    [d, c, b, a + more]
}

fn show<T: std::fmt::Debug>(value: T) -> String {
    format!("{value:?}")
}

static LARGE: fn([u64; 4], u64) -> [u64; 4] = large;

fn main() {
    println!("{}", consume(Box::new(&show::<u32>)));
    println!("{}", share(&&show));
    let reference = &LARGE;
    let calls: [Box<dyn Fn([u64; 4], u64) -> [u64; 4]>; 4] = [
        Box::new(&large),
        Box::new(LARGE),
        Box::new(&LARGE),
        Box::new(&reference),
    ];
    for (i, call) in calls.iter().enumerate() {
        println!("{:?}", call([1, 2, 3, 4], i as u64));
    }
    let some: Box<dyn FnOnce(u8) -> Option<u8>> = Box::new(&Some);
    println!("{:?}", some(1));
    let mut counters: Box<dyn FnMut(&mut Counter) -> u32> = Box::new(&Counter::next);
    let mut counter = Counter(7);
    println!("{} {}", counters(&mut counter), counters(&mut counter));
}

struct Counter(u32);

impl Counter {
    fn next(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}
