#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EhModel(pub u8);
impl EhModel {
    pub const Course: Self = Self(0);
    pub const Host: Self = Self(1);
}

pub use super::machine_exception_tables_h::ExceptionLanding as EhLanding;
use super::machine_exception_tables_h::ExceptionTables;
#[derive(Default)]
pub struct EhTables {
    pub tables: ExceptionTables,
    pub slot: i32,
    /// For Microsoft's C++ runtime: where the frame has `env`, the word the
    /// runtime notes its state in and the objects that handlers catch, and the
    /// states and handlers of the frame.
    pub cxx: bool,
    pub cxx_slots: Vec<i32>,
    pub cxx_states: Vec<CxxState>,
    pub cxx_handlers: Vec<CxxHandler>,
}

/// One `catch` handler of the `try` whose states are `low..=high`.
#[derive(Clone, Copy)]
pub struct CxxHandler {
    pub low: i32,
    pub high: i32,
    pub adjectives: u32,
    /// The symbol of the type descriptor, `kNoId` for `...`.
    pub r#type: u32,
    /// Its place in `cxx_slots`, -1 if the runtime fills no variable.
    pub slot: i32,
    pub function: u32,
}

/// One unwind state: the symbol that marks its landing pad, the state after it
/// and the function that leaves it, `kNoId` for none. That gets the address
/// of the slot whose place in `cxx_slots` is `slot`.
#[derive(Clone, Copy)]
pub struct CxxState {
    pub mark: u32,
    pub next: i32,
    pub action: u32,
    pub slot: u32,
}
impl EhTables {
    pub fn clear(&mut self) {
        self.tables.clear();
        self.slot = 0;
        self.cxx = false;
        self.cxx_slots.clear();
        self.cxx_states.clear();
        self.cxx_handlers.clear();
    }
}
// Public base inheritance keeps one shared owner; field syntax uses Deref.
impl std::ops::Deref for EhTables {
    type Target = ExceptionTables;
    fn deref(&self) -> &ExceptionTables {
        &self.tables
    }
}
impl std::ops::DerefMut for EhTables {
    fn deref_mut(&mut self) -> &mut ExceptionTables {
        &mut self.tables
    }
}
