//! `f(x)` with `f: Box<dyn FnOnce(..)>` takes the closure out of `f` before
//! it evaluates `x`: if `x` leaves, what the closure captured is destroyed.

struct Loud(&'static str);

impl Loud {
    fn say(&self, what: &str) {
        println!("  {what} {}", self.0);
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        self.say("drop");
    }
}

type Call = Box<dyn FnOnce(u32, Loud) -> u32>;

/// A closure that holds a `Loud` of this name.
fn call(name: &'static str) -> Call {
    let held = Loud(name);
    Box::new(move |n, argument| {
        held.say("call");
        argument.say("with");
        n + 1
    })
}

fn returns(call: Call, n: Option<u32>) -> Option<u32> {
    let local = Loud("local");
    let result = call(n?, Loud("argument"));
    local.say("still");
    Some(result)
}

fn leaves(names: [&'static str; 3]) -> u32 {
    let mut sum = 0;
    for (n, name) in (0..).zip(names) {
        sum += call(name)(
            match n {
                0 => n,
                1 => continue,
                _ => break,
            },
            Loud("argument"),
        );
    }
    sum
}

struct Pair {
    first: Call,
    second: Call,
}

/// Two callees wait here.
fn nested(pair: Pair, n: Option<u32>) -> Option<u32> {
    let n = (pair.first)((pair.second)(n?, Loud("inner")), Loud("outer"));
    Some(n)
}

fn main() {
    println!("{:?}", returns(call("a"), Some(1)));
    println!("{:?}", returns(call("b"), None));
    println!("{}", leaves(["c", "d", "e"]));
    for n in [Some(5), None] {
        let pair = Pair {
            first: call("first"),
            second: call("second"),
        };
        println!("{:?}", nested(pair, n));
    }
}
