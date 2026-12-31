//! A constant can hold a pointer to an object's method, or a callable object
//! of it. This is no function's address in the program's text: what it points
//! to looks up the method in the vtable of its first argument.

trait Shape {
    fn area(&self) -> u32;
    fn sides(&self) -> u32 {
        4
    }
    fn fits(&self, limit: u32) -> bool {
        self.area() < limit
    }
}

/// `&dyn Shape` in a signature is for every lifetime of the object, which a
/// method is not.
type Any = dyn Shape;

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

struct Triangle;

impl Shape for Triangle {
    fn area(&self) -> u32 {
        6
    }
    fn sides(&self) -> u32 {
        3
    }
}

struct Methods {
    name: &'static str,
    of_objects: fn(&Any) -> u32,
    of_squares: Option<fn(&Square) -> u32>,
}

static METHODS: [Methods; 2] = [
    Methods {
        name: "area",
        of_objects: Shape::area,
        of_squares: Some(Shape::area),
    },
    Methods {
        name: "sides",
        of_objects: Any::sides,
        of_squares: None,
    },
];

const FITS: fn(&Any, u32) -> bool = Shape::fits;
const SQUARE_FITS: fn(&Square, u32) -> bool = Shape::fits;

/// A callable object in a constant.
const CALL: &dyn Fn(&Any) -> u32 = &Shape::sides;

fn main() {
    for methods in &METHODS {
        let object = (methods.of_objects)(&Triangle);
        let square = methods.of_squares.map(|method| method(&Square(3)));
        println!("{} {object} {square:?}", methods.name);
    }
    println!("{} {}", FITS(&Triangle, 7), SQUARE_FITS(&Square(3), 7));
    println!("{} {}", CALL(&Square(1)), CALL(&Triangle));
}
