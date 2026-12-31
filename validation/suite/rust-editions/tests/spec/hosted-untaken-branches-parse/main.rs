//! `cfg_select!` parses every branch, and looks up names only in the one it
//! takes. The others may hold any type, object types with bounds included.

pub trait Shape {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

cfg_select! {
    drawn => {
        type Made = Box<dyn Shape + Drawn>;
        fn shape() -> Made {
            Box::new(backend::Square::new(3))
        }
    }
    _ => {
        fn shape() -> Option<Box<dyn Shape>> {
            Some(Box::new(Square(3)))
        }
    }
}

#[cfg(does_not_parse)]
cfg_select! {
    drawn => { fn other(side) {} }
    _ => {}
}

fn main() {
    println!("{:?}", shape().map(|shape| shape.area()));
    let width = cfg_select! {
        drawn => { (&0 as &dyn Drawn).width() }
        _ => { 7 }
    };
    println!("{width}");
}
