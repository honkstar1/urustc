//! A value that becomes `&dyn Fn(&T)` decides `T` by the bounds that it
//! meets, although the object's own lifetime stands in front of the `T`.
//! What is decided must then hold for every such lifetime.

use std::fmt::Debug;
use std::rc::Rc;

fn each<T>(all: &[T], see: &mut dyn FnMut(&T)) {
    for one in all {
        see(one);
    }
}

/// `T` is known by `see` only: `count` has no other use of it.
fn count<T: Default>(see: &dyn Fn(&T) -> bool) -> usize {
    (0..3).filter(|_| see(&T::default())).count()
}

fn through<T: Debug>(all: &[T], mut see: impl FnMut(&T)) {
    each(all, &mut see);
}

fn counted<T: Default, F: Fn(&T) -> bool>(see: F) -> usize {
    count(&see)
}

fn is_empty(text: &String) -> bool {
    text.is_empty()
}

fn all_hold<T: Default>(checks: Vec<Rc<dyn Fn(&T) -> bool>>) -> bool {
    checks.iter().all(|check| check(&T::default()))
}

// The same for a trait of this crate with a lifetime in its arguments.

trait Visit<T> {
    fn visit(&self, one: T) -> String;
}

struct Number(u8);

impl<'a> Visit<&'a u8> for Number {
    fn visit(&self, one: &'a u8) -> String {
        format!("{}", self.0 + one)
    }
}

fn visited<T: Default>(visitor: &dyn for<'a> Visit<&'a T>) -> String {
    visitor.visit(&T::default())
}

#[cfg(two_answers)]
fn wrong<F: Fn(&u8) -> bool + Fn(&u16) -> bool>(see: F) -> usize {
    count(&see)
}

#[cfg(one_lifetime)]
fn wrong<'a, F: Fn(&'a u8) -> bool>(see: F) -> usize {
    count(&see)
}

fn main() {
    let mut text = String::new();
    through(&[1, 2, 3], |one| text += &format!("{one:?};"));
    println!("{text}");
    println!("{} {}", counted(|one: &u8| *one == 0), count(&is_empty));
    println!("{}", all_hold(vec![Rc::new(is_empty), Rc::new(is_empty)]));
    println!("{}", visited(&Number(7)));
}
