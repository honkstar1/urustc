//! `Column::scoring` is a function of every `dyn Column` too. It can be passed
//! as a callable or be the value of a callable object, and it then looks up
//! its method in the vtable.

use std::rc::Rc;

trait Column {
    fn scoring(&self) -> bool;
    fn add(&mut self, count: u32) -> u32;
    fn owners(self: Rc<Self>) -> usize;
    fn close(self: Box<Self>) -> String;
    fn width(&self) -> u32 {
        7
    }
}

struct Text(&'static str);

impl Column for Text {
    fn scoring(&self) -> bool {
        self.0.len() > 3
    }
    fn add(&mut self, count: u32) -> u32 {
        self.0.len() as u32 + count
    }
    fn owners(self: Rc<Self>) -> usize {
        Rc::strong_count(&self)
    }
    fn close(self: Box<Self>) -> String {
        format!("closed {}", self.0)
    }
}

struct Number(u32);

impl Column for Number {
    fn scoring(&self) -> bool {
        false
    }
    fn add(&mut self, count: u32) -> u32 {
        self.0 += count;
        self.0
    }
    fn owners(self: Rc<Self>) -> usize {
        100 + Rc::strong_count(&self)
    }
    fn close(self: Box<Self>) -> String {
        format!("closed {}", self.0)
    }
    fn width(&self) -> u32 {
        3
    }
}

/// In an alias, the object's lifetime is `'static`. Behind a `&`, it would be
/// the reference's, but a method is for one lifetime of the object.
type Any = dyn Column;

/// An object may have methods of its own.
impl Any {
    fn silent(&self) -> bool {
        !self.scoring()
    }
}

fn columns() -> Vec<Box<Any>> {
    vec![
        Box::new(Number(5)),
        Box::new(Text("name")),
        Box::new(Text("id")),
    ]
}

fn twice(mut add: impl FnMut(&mut Any, u32) -> u32, column: &mut Any) -> u32 {
    add(column, 2);
    add(column, 3)
}

fn once<T, R>(call: impl FnOnce(T) -> R, value: T) -> R {
    call(value)
}

type Check = Box<dyn Fn(&Any) -> bool>;

fn passed() {
    let columns = columns();
    let refs = || columns.iter().map(|column| &**column);
    println!(
        "{} {:?}",
        refs().any(Column::scoring),
        refs().position(Column::scoring)
    );
    println!("{:?}", refs().map(Column::width).collect::<Vec<_>>());
    println!("{:?}", refs().map(Any::silent).collect::<Vec<_>>());
    println!(
        "{} {}",
        twice(Column::add, &mut Number(1)),
        twice(&mut Column::add, &mut Text("id"))
    );
    let shared: Rc<Any> = Rc::new(Number(0));
    println!(
        "{} {}",
        once(Column::owners, shared.clone()),
        once(&Column::owners, shared)
    );
    println!(
        "{:?}",
        columns.into_iter().map(Column::close).collect::<Vec<_>>()
    );
    let mut counters: Vec<Box<dyn Iterator<Item = u32>>> = vec![Box::new(1..3), Box::new(4..9)];
    println!(
        "{:?}",
        counters
            .iter_mut()
            .map(|i| &mut **i)
            .map(Iterator::next)
            .collect::<Vec<_>>()
    );
}

fn stored() {
    let checks: [(&str, Check); 3] = [
        ("scoring", Box::new(Column::scoring)),
        ("silent", Box::new(Any::silent)),
        ("wide", Box::new(|column| column.width() > 5)),
    ];
    for (name, check) in &checks {
        println!("{name} {} {}", check(&Text("name")), check(&Number(2)));
    }
    let mut add: Box<dyn FnMut(&mut Any, u32) -> u32> = Box::new(Column::add);
    let mut number = Number(3);
    add(&mut number, 4);
    println!("{}", add(&mut number, 5));
    let close: Box<dyn FnOnce(Box<Any>) -> String> = Box::new(Column::close);
    println!("{}", close(Box::new(number)));
    // Of a type with the trait, it is a callable object as before.
    let width: &dyn Fn(&Number) -> u32 = &Column::width;
    println!("{}", width(&Number(0)));
}

/// References to constant pointers, each in a body of its own.
fn constant_checks() -> [&'static fn(&Any) -> bool; 2] {
    [
        &(Any::silent as fn(&Any) -> bool),
        &(Column::scoring as fn(&Any) -> bool),
    ]
}

fn constant_width() -> &'static fn(&Any) -> u32 {
    &(Column::width as fn(&Any) -> u32)
}

fn main() {
    passed();
    stored();
    let [silent, scoring] = constant_checks();
    println!("{} {}", silent(&Number(1)), scoring(&Number(1)));
    println!("{}", constant_width()(&Text("four")));
}
