//! In `p as *mut _`, a later use may say that the pointee is an object. The
//! pointer then needs a vtable, and its pointee the trait.

use std::fmt::Debug;
use std::ptr::NonNull;

trait Shape: Debug {
    fn area(&self) -> u32;
}

#[derive(Debug)]
struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

impl Drop for Square {
    fn drop(&mut self) {
        println!("drop {self:?}");
    }
}

impl Shape for u8 {
    fn area(&self) -> u32 {
        *self as u32
    }
}

/// Owns its value without a `Box` in its type.
struct Owned<T: ?Sized>(NonNull<T>);

impl<T: ?Sized> Drop for Owned<T> {
    fn drop(&mut self) {
        // SAFETY: both constructors below take the pointer from a box.
        drop(unsafe { Box::from_raw(self.0.as_ptr()) });
    }
}

/// An argument decides.
fn owned<S: Shape + 'static>(shape: S) -> Owned<dyn Shape> {
    let pointer = Box::into_raw(Box::new(shape));
    Owned(unsafe { NonNull::new_unchecked(pointer as *mut _) })
}

/// The result type decides, and its lifetime counts.
fn debug<'a>(value: *const &'a str) -> *const (dyn Debug + 'a) {
    value as *const _
}

struct Labeled<T: ?Sized> {
    label: char,
    shape: T,
}

/// The object is the last field of a struct.
fn labeled(value: *mut Labeled<u8>) -> *mut Labeled<dyn Shape> {
    value as *mut Labeled<_>
}

/// A statement behind the cast decides, which may also drop `mut`.
fn later(mut byte: u8) -> [u32; 2] {
    let pointer: *mut u8 = &mut byte;
    let changing = pointer as *mut _;
    let reading = pointer as *const _;
    let objects: (*mut dyn Shape, *const dyn Shape) = (changing, reading);
    unsafe { [(*objects.0).area(), (*objects.1).area()] }
}

// Without `Shape`, there is no vtable to call `area` from.
#[cfg(unmet)]
fn main() {
    let mut number = 5;
    let shape: *mut dyn Shape = &mut number as *mut _;
    println!("{}", unsafe { (*shape).area() });
}

// An object's vtable serves no unrelated trait.
#[cfg(other_object)]
fn main() {
    let shape: *mut dyn Shape = &mut 5u8;
    let text: *mut dyn AsRef<str> = shape as *mut _;
    println!("{}", unsafe { (*text).as_ref() });
}

#[cfg(shared)]
fn main() {
    let shape: *mut dyn Shape = &5u8 as *mut _;
    println!("{}", unsafe { (*shape).area() });
}

#[cfg(not(any(unmet, other_object, shared)))]
fn main() {
    let shapes = [owned(Square(3)), owned(7)];
    for shape in &shapes {
        println!("{}", unsafe { shape.0.as_ref() }.area());
    }
    drop(shapes);
    println!("{:?}", unsafe { &*debug(&"text") });
    let mut value = Labeled {
        label: 'l',
        shape: 9,
    };
    let value = unsafe { &*labeled(&mut value) };
    println!("{} {}", value.label, value.shape.area());
    println!("{:?}", later(4));
}
