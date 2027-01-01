//! `impl<T> Unpin for Handle<T> where [T]: Never`: another crate may implement
//! its trait `Never` for more types, but for no slice if `Never: Sized`.

use std::cell::Cell;
use std::marker::PhantomData;
use store::{Hardly, Kept, Never, Seldom};

/// Never `Unpin`, so that it may say itself how it is kept.
struct Handle<T>(u32, PhantomData<T>);

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        Handle(self.0, PhantomData)
    }
}

#[cfg(not(any(later, sized)))]
impl<T> Unpin for Handle<T> where [T]: Never {}

/// The other crate may say one day that slices are `Later`.
#[cfg(later)]
impl<T> Unpin for Handle<T> where [T]: store::Later {}

/// An array has a size, and may be `Never` after all.
#[cfg(sized)]
impl<T> Unpin for Handle<T> where [T; 1]: Never {}

impl<T> Kept for Handle<T> {
    fn kept(&self) -> String {
        format!("handle {}", self.0)
    }
}

#[derive(Clone)]
struct Counted<T>(Cell<u8>, PhantomData<T>);

impl<T> Unpin for Counted<T> where (u8, [T]): Seldom {}

impl<T> Kept for Counted<T> {
    fn kept(&self) -> String {
        self.0.set(self.0.get() + 1);
        format!("use {}", self.0.get())
    }
}

#[derive(Clone)]
struct Named<T>(&'static str, PhantomData<T>);

impl<T> Unpin for Named<T> where dyn Fn(T): Hardly {}

impl<T> Kept for Named<T> {
    fn kept(&self) -> String {
        self.0.to_string()
    }
}

fn main() {
    println!("{} {}", 7u32.kept(), [1u8; 3].kept());
    println!("{}", Handle::<String>(5, PhantomData).clone().kept());
    let counted = Counted::<u8>(Cell::new(0), PhantomData);
    println!("{} {}", counted.kept(), counted.kept());
    println!("{}", Named::<u8>("name", PhantomData).kept());
}
