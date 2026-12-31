//! A captured value is spelled in the file where the macro was called. An
//! attribute in another file reads it there.

#[macro_use]
mod settings;
mod shapes;

fn main() {
    println!("{} {}", shapes::ORDER, shapes::SIDES);
    println!("{} {}", shapes::area(2, 3), align_of::<shapes::Square>());
}
