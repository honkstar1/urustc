//! `trait Words<'a>: Fn(usize) -> &'a str` gives calls of a `dyn Words<'a>`
//! their result for `'a`. A closure that makes such a call may keep the result
//! as long as `'a` and no longer.

trait Words<'a>: Fn(usize) -> &'a str {}
impl<'a, F: Fn(usize) -> &'a str> Words<'a> for F {}

type First = for<'w> fn(&'w dyn Words<'w>) -> &'w str;

/// The supertrait may be reached through another one, and name a type.
trait Lookup<'a, T: 'a>: Find<'a, T> {}
trait Find<'a, T: 'a>: Fn(&str) -> Option<&'a T> {}
impl<'a, T: 'a, F: Fn(&str) -> Option<&'a T>> Find<'a, T> for F {}
impl<'a, T: 'a, F: Fn(&str) -> Option<&'a T>> Lookup<'a, T> for F {}

fn first() -> First {
    |words| words(0)
}

fn joined<'a>(words: Box<dyn Words<'a> + 'a>, count: usize) -> Vec<&'a str> {
    (0..count).map(|at| words(at)).collect()
}

/// The numbers outlive the lookup and the key.
fn either<'a>(lookup: &dyn Lookup<'a, u32>, keys: [String; 2]) -> Option<&'a u32> {
    keys.iter().find_map(|key| lookup(key))
}

/// What a closure promises for every `'w` can't be `'static`.
#[cfg(forever)]
fn forever() -> for<'w> fn(&'w dyn Words<'w>) -> &'static str {
    |words| words(0)
}

#[cfg(forever)]
fn freed() -> &'static str {
    let text = String::from("freed");
    forever()(&|_| &text)
}

#[cfg(boxed)]
fn boxed() -> for<'w> fn(Box<dyn Lookup<'w, u32> + 'w>) -> Option<&'static u32> {
    |lookup| {
        let found = lookup("one");
        found
    }
}

#[cfg(boxed)]
fn freed() -> Option<&'static u32> {
    let number = Box::new(7);
    boxed()(Box::new(|_| Some(&*number)))
}

fn main() {
    let text = String::from("fig melon plum");
    let word = |at: usize| text.split(' ').nth(at).unwrap_or("none");
    println!("{}", first()(&word));
    println!("{:?}", joined(Box::new(word), 4));

    let numbers = [("one", 1), ("two", 2)];
    let found = {
        let lookup = |key: &str| numbers.iter().find(|n| n.0 == key).map(|n| &n.1);
        either(&lookup, ["three".to_string(), "two".to_string()])
    };
    println!("{found:?}");
    #[cfg(any(forever, boxed))]
    println!("{:?}", freed());
}
