//! With `trait Value<'heap>: 'heap`, the bound `T: for<'heap> Value<'heap>` says
//! that `T` outlives every lifetime, `'static` among them.

trait Value<'heap>: 'heap {
    fn show(&self) -> String;
}

trait Number<'heap>: Value<'heap> {
    fn add(&mut self, more: u32);
}

struct Count(u32);

impl Value<'_> for Count {
    fn show(&self) -> String {
        format!("count {}", self.0)
    }
}

impl Number<'_> for Count {
    fn add(&mut self, more: u32) {
        self.0 += more;
    }
}

struct Word<'heap>(&'heap str);

impl<'heap> Value<'heap> for Word<'heap> {
    fn show(&self) -> String {
        format!("word {}", self.0)
    }
}

fn leak<T: 'static>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

fn keep<T: for<'heap> Value<'heap>>(value: T) -> String {
    leak(value).show()
}

fn keep_sum<T: for<'heap> Number<'heap>>(mut number: T, more: u32) -> String {
    number.add(more);
    leak(number).show()
}

#[cfg(one_lifetime)]
fn keep_one<'heap, T: Value<'heap>>(value: T) -> String {
    leak(value).show()
}

#[cfg(by_reference)]
fn keep_reference<T: for<'heap> Value<'heap>>(value: &T) -> String {
    leak(value).show()
}

struct Slot<'heap, T: Value<'heap>> {
    value: &'heap T,
}

impl<'heap, T: Value<'heap>> Slot<'heap, T> {
    fn show(&self) -> String {
        self.value.show()
    }
}

fn slot<'heap, T: for<'any> Value<'any>>(value: &'heap T, kept: bool) -> Slot<'heap, T> {
    let none: Option<Slot<'static, T>> = None;
    match none {
        Some(slot) if kept => slot,
        _ => Slot { value },
    }
}

fn main() {
    println!("{} {}", keep(Count(3)), keep_sum(Count(3), 4));
    println!("{}", slot(&Count(5), true).show());

    let text = String::from("local");
    println!(
        "{}",
        Slot {
            value: &Word(&text)
        }
        .show()
    );
    #[cfg(borrowed_value)]
    println!("{}", keep(Word(&text)));
}
