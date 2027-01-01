//! The scope numbers Microsoft names give local entities (the reference
//! compiler's "MS mangling number"): every scope that can hold declarations
//! takes the next number of its function, counted from the syntax, and a
//! declaration takes the number of the innermost such scope.
use std::cell::Cell;

/// The current scope of a function body before its outermost block.
const BODY: u16 = u16::MAX;

/// The current scope's number (low half) and the last one its function has
/// given out (high half); both are zero outside function bodies.
#[derive(Default)]
pub struct MsScopeNumbers(Cell<u32>);

impl MsScopeNumbers {
    pub fn save(&self) -> u32 {
        self.0.get()
    }

    pub fn restore(&self, saved: u32) {
        self.0.set(saved);
    }

    /// The number a declaration in the current scope has.
    pub fn current(&self) -> u16 {
        self.0.get() as u16
    }

    /// A function or lambda body: its outermost block, entered next, is 2.
    /// The blocks inside continue from the last number of the function around
    /// it (1 at namespace scope), which the body leaves as it was.
    /// Counting starts here, for Microsoft mode only (`enabled`); everywhere
    /// else the state stays zero and the other calls do nothing.
    pub fn enter_function(&self, enabled: bool) -> u32 {
        let saved = self.0.get();
        if enabled {
            self.0.set((saved >> 16).max(1) << 16 | u32::from(BODY));
        }
        saved
    }

    /// A class body. A local class or a class template takes a number that
    /// its member functions' blocks continue from.
    pub fn enter_class(&self, counted: bool) -> u32 {
        let saved = self.0.get();
        if counted {
            self.0.set(((saved >> 16).max(1) + 1) << 16);
        }
        saved
    }

    /// A nested scope; give the result to `leave`.
    pub fn enter(&self) -> u16 {
        let state = self.0.get();
        if state == 0 {
            return 0;
        }
        let last = (state >> 16).wrapping_add(1) & 0xffff;
        let enclosing = state as u16;
        let current = if enclosing == BODY { 2 } else { last };
        self.0.set(last << 16 | current);
        enclosing
    }

    /// Back to the enclosing scope; the numbers given out stay taken.
    pub fn leave(&self, enclosing: u16) {
        self.0
            .set(self.0.get() & 0xffff_0000 | u32::from(enclosing));
    }

    /// A compound statement as the body of `if` or `while` takes a number
    /// from the statement's own scope before its own.
    pub fn bump(&self) {
        let state = self.0.get();
        if state != 0 {
            self.0.set(state.wrapping_add(0x1_0001));
        }
    }

    /// The unbraced body of `for` or `switch` shares the statement's number.
    pub fn unbump(&self) {
        let state = self.0.get();
        if state != 0 {
            self.0.set(state.wrapping_sub(0x1_0001));
        }
    }
}
