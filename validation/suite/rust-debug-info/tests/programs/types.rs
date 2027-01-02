//! Values of every kind of type.
#![allow(dead_code)]

use std::fmt::Debug;
use std::num::NonZeroU32;
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}

struct Pair<A, B>(A, B);

struct Unit;

#[derive(Clone, Copy)]
enum Color {
    Red,
    Green = 5,
    Blue,
}

enum Shape {
    Empty,
    Circle(u32),
    Rect { wide: u16, high: u16 },
}

enum Only {
    One(u8),
}

union Bits {
    int: u32,
    float: f32,
}

struct Table<const ROWS: usize> {
    rows: [[u8; 2]; ROWS],
}

mod inner {
    pub struct Hidden {
        pub depth: u8,
    }
}

fn numbers() -> i64 {
    let small: i8 = -5;
    let byte = 200u8;
    let letter = 'z';
    let truth = true;
    let real = 2.5f64;
    let half = 0.5f32;
    let wide = -3i64;
    let huge = 1u128 << 70;
    let size = 9usize;
    wide + i64::from(small) // [numbers]
}

fn records() -> i32 {
    let point = Point { x: 3, y: -4 };
    let pair = Pair(7u8, point);
    let tuple = (1u16, 'x', [1u8, 2, 3]);
    let nothing = ();
    let unit = Unit;
    let bits = Bits { float: 1.0 };
    let table = Table::<2> {
        rows: [[1, 2], [3, 4]],
    };
    let hidden = inner::Hidden { depth: 2 };
    let near = &point;
    let boxed = Box::new(point);
    let array = [point; 2];
    near.x + boxed.y // [records]
}

fn choices() -> u32 {
    let red = Color::Red;
    let green = Color::Green;
    let empty = Shape::Empty;
    let circle = Shape::Circle(8);
    let rect = Shape::Rect { wide: 2, high: 3 };
    let only = Only::One(4);
    let some = Some(6u32);
    let none: Option<u32> = None;
    let nonzero = NonZeroU32::new(5);
    let zero = NonZeroU32::new(0);
    let good: Result<u8, Point> = Ok(1);
    let bad: Result<u8, Point> = Err(Point { x: 1, y: 2 });
    let reference = Some(&red);
    let missing: Option<&Color> = None;
    u32::from(some.is_some()) // [choices]
}

fn views(text: &str, slice: &[i32], shown: &dyn Debug, call: fn() -> u32) -> usize {
    text.len() + slice.len() // [views]
}

struct Tailed<T: ?Sized> {
    count: u32,
    tail: T,
}

fn tails(list: &Tailed<[u16]>, object: &Tailed<dyn Debug>, shared: Rc<str>) -> usize {
    list.tail.len() + shared.len() // [tails]
}

fn main() {
    let total = numbers() + i64::from(records()) + i64::from(choices());
    let length = views("text", &[5, 6], &Color::Blue.code(), choices);
    let list = Tailed { count: 3, tail: [1, 2] };
    let object = Tailed { count: 4, tail: 'x' };
    let length = length + tails(&list, &object, Rc::from("shared"));
    println!("{total} {length}");
}

impl Color {
    fn code(self) -> u8 {
        self as u8 // [method]
    }
}
