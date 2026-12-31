//! An equality that an object inherits from a supertrait may name a lifetime of
//! the object's `for` only if the supertrait's own arguments name it too.

trait Convert<T> {
    type Out;
    fn convert(&self, value: T) -> Self::Out;
}

trait Shorten<T>: Convert<T, Out = T> {}

trait Items<T>: Iterator<Item = T> {}

impl<T, I: Iterator<Item = T>> Items<T> for I {}

struct Skip(usize);

impl<'x> Convert<&'x str> for Skip {
    type Out = &'x str;

    fn convert(&self, value: &'x str) -> &'x str {
        &value[self.0..]
    }
}

impl<'x> Shorten<&'x str> for Skip {}

fn shorten_local(rule: &dyn for<'x> Shorten<&'x str>) -> usize {
    let local = String::from("lifetimes");
    rule.convert(&local).len()
}

fn longest<'a>(items: &mut dyn Items<&'a str>) -> Option<&'a str> {
    items.max_by_key(|item| item.len())
}

#[cfg(every_item)]
fn count(items: &mut dyn for<'x> Items<&'x str>) -> usize {
    items.count()
}

#[cfg(every_lifetime)]
trait Words<'a>: Iterator<Item = &'a str> {}
#[cfg(every_lifetime)]
type AnyWords = Box<dyn for<'x> Words<'x>>;

fn main() {
    println!("shortened to {}", shorten_local(&Skip(4)));
    let text = String::from("one three five");
    println!("longest {:?}", longest(&mut text.split(' ')));
    #[cfg(every_lifetime)]
    println!("{}", size_of::<AnyWords>());
}
