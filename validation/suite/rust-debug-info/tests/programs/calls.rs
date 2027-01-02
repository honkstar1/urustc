//! Functions of every kind, by the names that a debugger shows.

struct Stack<T> {
    items: Vec<T>,
}

impl<T: Copy> Stack<T> {
    fn push(&mut self, item: T) -> usize {
        self.items.push(item);
        self.items.len() // [method]
    }
}

trait Area {
    fn area(&self) -> u32;

    fn twice(&self) -> u32 {
        let once = self.area();
        once * 2 // [provided]
    }
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        let side = self.0;
        side * side // [area]
    }
}

struct Noisy<'a>(&'a mut u32);

impl Drop for Noisy<'_> {
    fn drop(&mut self) {
        *self.0 += 1; // [drop]
    }
}

mod deep {
    pub mod down {
        pub fn below(n: u32) -> u32 {
            fn nested(n: u32) -> u32 {
                n + 1 // [nested]
            }
            nested(n) // [below]
        }
    }
}

fn largest<T: PartialOrd + Copy, const N: usize>(values: &[T; N]) -> T {
    let mut best = values[0];
    for &value in values {
        if value > best {
            best = value;
        }
    }
    best // [generic]
}

fn leave(flag: bool, count: &mut u32) -> u32 {
    let noisy = Noisy(count);
    if flag {
        return *noisy.0;
    }
    0
}

extern "C" fn foreign(n: i32) -> i32 {
    n - 1 // [foreign]
}

fn main() {
    let mut stack = Stack { items: vec![1u8] };
    stack.push(2);
    let area = Square(3).twice();
    let below = deep::down::below(4);
    let best = largest(&[2.5f32, 7.5, 1.0]);
    let mut count = 0;
    leave(true, &mut count);
    let less = foreign(3);
    println!("{} {area} {below} {best} {count} {less}", stack.items.len()); // [end]
}
