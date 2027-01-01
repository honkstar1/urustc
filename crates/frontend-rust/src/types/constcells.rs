//! The values that the products and references of constants name, by number.
//!
//! The constants of a crate can hold many (a library that describes each
//! exported function in a buffer of 32 KiB makes a million for thirty of
//! them), and each thread that types bodies works on a copy of the crate's
//! state. The copies share what there was ([`Cells::share`]) and add what
//! they evaluate to a list of their own.

use super::discr::Value;
use std::ops::{Index, IndexMut, Range};
use std::sync::Arc;

/// How many values are worth sharing.
const MANY: usize = 1 << 12;

#[derive(Clone, Default)]
pub struct Cells {
    /// The shared values, in runs, each with the number of its first. A
    /// product's are in one.
    shared: Vec<(usize, Arc<Vec<Value>>)>,
    /// The number of the first value of `own`.
    base: usize,
    own: Vec<Value>,
}

impl Cells {
    pub fn len(&self) -> usize {
        self.base + self.own.len()
    }

    pub fn push(&mut self, value: Value) {
        self.own.push(value);
    }

    pub fn extend_from_slice(&mut self, values: &[Value]) {
        self.own.extend_from_slice(values);
    }

    /// Appends a copy of the values `cells`.
    pub fn extend_from_within(&mut self, cells: Range<usize>) {
        if cells.start >= self.base {
            (self.own).extend_from_within(cells.start - self.base..cells.end - self.base);
            return;
        }
        let (run, at) = self.run(cells.start);
        let run = Arc::clone(&self.shared[run].1);
        self.own.extend_from_slice(&run[at..at + cells.len()]);
    }

    /// Leaves the first `len` values.
    pub fn truncate(&mut self, len: usize) {
        while len < self.base {
            let (first, run) = self.shared.pop().expect("a run before the own values");
            self.own = Arc::unwrap_or_clone(run);
            self.base = first;
        }
        self.own.truncate(len - self.base);
    }

    /// Lets the copies from here on share the values there are.
    pub fn share(&mut self) {
        if self.own.len() < MANY {
            return;
        }
        let own = std::mem::take(&mut self.own);
        self.base += own.len();
        let last = self.shared.last_mut();
        match last.and_then(|(_, run)| Arc::get_mut(run)) {
            Some(run) => run.extend_from_slice(&own),
            None => self.shared.push((self.base - own.len(), Arc::new(own))),
        }
    }

    /// The run that holds shared value `at`, and its place there.
    fn run(&self, at: usize) -> (usize, usize) {
        let run = self.shared.partition_point(|&(first, _)| first <= at) - 1;
        (run, at - self.shared[run].0)
    }
}

impl Extend<Value> for Cells {
    fn extend<I: IntoIterator<Item = Value>>(&mut self, values: I) {
        self.own.extend(values);
    }
}

impl Index<usize> for Cells {
    type Output = Value;

    fn index(&self, at: usize) -> &Value {
        match at.checked_sub(self.base) {
            Some(at) => &self.own[at],
            None => {
                let (run, at) = self.run(at);
                &self.shared[run].1[at]
            }
        }
    }
}

impl IndexMut<usize> for Cells {
    fn index_mut(&mut self, at: usize) -> &mut Value {
        &mut self[at..at + 1][0]
    }
}

/// The values of one product.
impl Index<Range<usize>> for Cells {
    type Output = [Value];

    fn index(&self, cells: Range<usize>) -> &[Value] {
        match cells.start.checked_sub(self.base) {
            Some(at) => &self.own[at..at + cells.len()],
            None if cells.is_empty() => &[],
            None => {
                let (run, at) = self.run(cells.start);
                &self.shared[run].1[at..at + cells.len()]
            }
        }
    }
}

impl IndexMut<Range<usize>> for Cells {
    fn index_mut(&mut self, cells: Range<usize>) -> &mut [Value] {
        match cells.start.checked_sub(self.base) {
            Some(at) => &mut self.own[at..at + cells.len()],
            None if cells.is_empty() => &mut [],
            None => {
                let (run, at) = self.run(cells.start);
                &mut Arc::make_mut(&mut self.shared[run].1)[at..at + cells.len()]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Cells, MANY, Value};

    fn chars(range: std::ops::Range<u32>) -> Vec<Value> {
        range.map(Value::Char).collect()
    }

    #[test]
    fn copies_share_what_there_was() {
        let many = MANY as u32;
        let mut cells = Cells::default();
        cells.extend_from_slice(&chars(0..many));
        cells.share();
        let mut copy = cells.clone();
        cells.extend_from_slice(&chars(many..2 * many));
        copy.push(Value::Unit);
        assert_eq!((cells.len(), copy.len()), (2 * MANY, MANY + 1));
        assert_eq!(cells[MANY], Value::Char(many));
        assert_eq!(copy[MANY], Value::Unit);
        // A second run, as a copy has the first.
        cells.share();
        assert_eq!(cells.shared.len(), 2);
        assert_eq!(cells[5..7], chars(5..7));
        assert_eq!(cells[MANY + 5..MANY + 7], chars(many + 5..many + 7));
        // A change stays with who makes it.
        cells[3] = Value::Vacant;
        assert_eq!((cells[3], copy[3]), (Value::Vacant, Value::Char(3)));
        // Without copies, the last run grows.
        cells.extend_from_slice(&chars(0..many));
        cells.share();
        assert_eq!((cells.shared.len(), cells.len()), (2, 3 * MANY));
    }

    #[test]
    fn shared_values_are_dropped_too() {
        let many = MANY as u32;
        let mut cells = Cells::default();
        cells.extend_from_slice(&chars(0..many));
        cells.share();
        let copy = cells.clone();
        cells.truncate(MANY - 2);
        cells.push(Value::Unit);
        assert_eq!((cells.len(), copy.len()), (MANY - 1, MANY));
        assert_eq!(cells[MANY - 2], Value::Unit);
        assert_eq!(copy[MANY - 2], Value::Char(many - 2));
        cells.extend_from_within(0..2);
        assert_eq!(cells[MANY - 1..MANY + 1], chars(0..2));
    }
}
