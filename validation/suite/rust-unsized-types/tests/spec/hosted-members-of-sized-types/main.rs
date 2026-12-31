//! An impl for a type without a size may leave out the trait's members that ask
//! `Self: Sized`, as no one could use them. So may one for `dyn Shape`.

trait Shape {
    fn doubled(self) -> Self
    where
        Self: Sized;

    fn twin(&self) -> (Self, Self)
    where
        Self: Copy;

    fn from_sides(sides: usize) -> Option<Self>
    where
        Self: Sized;

    fn sides(&self) -> usize;
}

impl Shape for u8 {
    fn doubled(self) -> u8 {
        self * 2
    }

    fn twin(&self) -> (u8, u8) {
        (*self, *self)
    }

    fn from_sides(sides: usize) -> Option<u8> {
        sides.try_into().ok()
    }

    fn sides(&self) -> usize {
        usize::from(*self)
    }
}

impl Shape for str {
    fn sides(&self) -> usize {
        self.len()
    }
}

/// The struct has a size as little as its last field.
struct Named<T: ?Sized> {
    name: &'static str,
    points: T,
}

impl<T> Shape for Named<[T]> {
    fn sides(&self) -> usize {
        self.points.len() + self.name.len()
    }
}

trait Solid {
    fn faces(&self) -> usize;
}

impl Solid for u8 {
    fn faces(&self) -> usize {
        6
    }
}

impl Shape for dyn Solid {
    fn sides(&self) -> usize {
        self.faces() * 4
    }
}

/// This one has a size.
#[cfg(sized)]
impl<T> Shape for Named<[T; 2]> {
    fn sides(&self) -> usize {
        2
    }
}

/// And `T` may have one.
#[cfg(maybe_sized)]
impl<T: ?Sized> Shape for Box<T> {
    fn sides(&self) -> usize {
        2
    }
}

fn main() {
    println!("{:?} {:?}", 4u8.doubled().twin(), u8::from_sides(300));
    println!("{}", "triangle".sides());
    let named: &Named<[char]> = &Named {
        name: "pair",
        points: ['a', 'b'],
    };
    println!("{}", named.sides());
    let solid: &dyn Solid = &1u8;
    println!("{}", solid.sides());
}
