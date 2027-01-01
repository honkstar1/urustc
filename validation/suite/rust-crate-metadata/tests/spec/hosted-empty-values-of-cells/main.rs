//! `&Value::NONE` lives for the whole program if nothing in the constant can
//! change. Its type may have a `Cell` elsewhere, so look at the value itself,
//! also if another crate has defined it.
use values::{Slot, Value};

/// What a name stands for. Names without a value get the constant.
struct Scope(Vec<(&'static str, Value)>);
impl Scope {
    fn get(&self, name: &str) -> &Value {
        for (key, value) in &self.0 {
            if *key == name {
                return value;
            }
        }
        &Value::NONE
    }
}

fn kind(value: &Value) -> String {
    match value {
        Value::None => "none".into(),
        Value::Text(text) => format!("text {text}"),
        Value::Counter(count) => {
            count.set(count.get() + 1);
            format!("counter {}", count.get())
        }
        Value::Late(late) => late.get().map_or("late".into(), kind),
    }
}

/// Neither borrows a local variable.
fn default() -> &'static Value {
    &Value::DEFAULT
}
fn slot() -> &'static Slot<u8> {
    &Slot::EMPTY
}

/// The counter is a new one for each use, and ends with the statement.
#[cfg(counter)]
fn start() -> &'static Value {
    &Value::START
}
#[cfg(behind)]
fn restart() -> &'static Value {
    &Value::RESTART
}

fn main() {
    let scope = Scope(vec![
        ("name", Value::Text("Ada".into())),
        ("visits", Value::START),
        ("age", Value::Late(Default::default())),
    ]);
    for name in ["name", "visits", "visits", "age", "city"] {
        println!("{name}: {}", kind(scope.get(name)));
    }
    println!("{} {}", kind(&Value::START), kind(&Value::RESTART));
    println!("{} {}", kind(default()), slot().0.is_none());
}
