//! A library has no code for a function whose where-clauses cannot hold, as
//! its body may call what does not exist. The others can be used.

use screens::{FromShared, Point, Screen, Show};

fn main() {
    let point = Point { x: 3 };
    println!("{} {}", Point::from_shared(&point).x, Point::kind());
    let screen: &dyn Show = &Screen { width: 80 };
    println!("{}", screen.show());

    #[cfg(of_an_impl)]
    println!("{}", Screen::kind());
    #[cfg(of_a_function)]
    println!("{:?}", screens::widths(&Screen { width: 1 }));
}
