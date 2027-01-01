use std::cell::{Cell, OnceCell};
use std::rc::Rc;

/// A value of some script. A few kinds can change behind a shared reference.
pub enum Value {
    None,
    Text(String),
    Counter(Cell<u32>),
    Late(Rc<OnceCell<Value>>),
}
impl Value {
    pub const NONE: Value = Value::None;
    pub const START: Value = Value::Counter(Cell::new(1));
    /// Defined by other constants of the type.
    pub const DEFAULT: Value = Self::NONE;
    pub const RESTART: Value = Self::START;
}

pub struct Slot<T>(pub Option<Cell<T>>);
impl<T> Slot<T> {
    pub const EMPTY: Slot<T> = Slot(None);
}
