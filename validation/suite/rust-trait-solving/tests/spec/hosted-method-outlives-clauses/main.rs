//! A method of an impl may require `T: 'static` where the trait requires
//! `Self::Value: 'static`, if the impl defines `type Value = T`.

use std::any::Any;

trait Slot {
    type Value;
    fn get(&self) -> &Self::Value;
    fn erase(&self) -> Box<dyn Any>
    where
        Self::Value: Clone + 'static;
}

struct Plain<T>(T);

impl<T> Slot for Plain<T> {
    type Value = T;

    fn get(&self) -> &T {
        &self.0
    }

    fn erase(&self) -> Box<dyn Any>
    where
        T: Clone + 'static,
    {
        Box::new(self.0.clone())
    }
}

struct Pair<I: Iterator>(I::Item, I::Item);

impl<I: Iterator> Slot for Pair<I> {
    type Value = I::Item;

    fn get(&self) -> &I::Item {
        &self.0
    }

    fn erase(&self) -> Box<dyn Any>
    where
        I::Item: Clone + 'static,
    {
        Box::new([self.0.clone(), self.1.clone()])
    }
}

#[cfg(element)]
impl<T> Slot for Vec<T> {
    type Value = Vec<T>;

    fn get(&self) -> &Vec<T> {
        self
    }

    fn erase(&self) -> Box<dyn Any>
    where
        Vec<T>: Clone,
        T: 'static,
    {
        Box::new(self.clone())
    }
}

#[cfg(other_parameter)]
impl<T, U> Slot for (T, U) {
    type Value = T;

    fn get(&self) -> &T {
        &self.0
    }

    fn erase(&self) -> Box<dyn Any>
    where
        T: Clone + 'static,
        U: 'static,
    {
        Box::new(self.0.clone())
    }
}

fn main() {
    let text = String::from("seven");
    println!("borrowed {}", Plain(text.as_str()).get());

    let number = Plain(7u8).erase();
    println!("number {:?}", number.downcast_ref::<u8>());

    let pair = Pair::<std::ops::Range<u16>>(3, 4);
    println!("first {}", pair.get());
    println!("both {:?}", pair.erase().downcast_ref::<[u16; 2]>());
}
