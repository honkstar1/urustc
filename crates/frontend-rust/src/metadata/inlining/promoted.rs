//! Which calls a promoted borrow evaluates.
//!
//! `&ptr::null_mut()` borrows a constant that the compiler evaluates, in
//! every client that compiles the body that it is in. It knows the functions
//! that may be called there ([`crate::types::Typed::is_promotable`]), not
//! what they are made of: such a call stays one.

use super::draft::{Draft, list_of, renamed};
use crate::bodies::{Place, Rvalue, StmtKind};
use crate::names::{FxMap, NONE, node_key};

impl Draft {
    /// Whether the value of a borrow in `promoted`, by its node's key, is
    /// computed from value `v`.
    pub fn promotes(&self, v: u32, promoted: &FxMap<u64, ()>) -> bool {
        let wanted = self.is(v);
        let borrows = self.blocks.iter().flat_map(|part| &part.stmts);
        let borrows = borrows.filter_map(|stmt| match stmt.kind {
            StmtKind::Value(v) if stmt.source != NONE => {
                let (file, node) = self.nodes[stmt.source as usize - 1];
                let borrow = matches!(self.values[v as usize].rvalue, Rvalue::Borrow(_));
                (borrow && promoted.contains_key(&node_key(file, node))).then_some(v)
            }
            _ => None,
        });
        let mut stack: Vec<u32> = borrows.collect();
        let mut seen = vec![
            false;
            if stack.is_empty() {
                0
            } else {
                self.values.len()
            }
        ];
        while let Some(at) = stack.pop() {
            let at = self.is(at);
            if at == wanted {
                return true;
            }
            if std::mem::replace(&mut seen[at as usize], true) {
                continue;
            }
            let rvalue = self.values[at as usize].rvalue;
            let mut places = Vec::new();
            renamed(
                rvalue,
                &mut |input| {
                    stack.push(input);
                    input
                },
                &mut |place| {
                    places.push(place);
                    place
                },
            );
            if let Some(list) = list_of(rvalue) {
                let list = list as usize;
                stack.extend(&self.args[list + 1..=list + self.args[list] as usize]);
            }
            for mut place in places {
                while let Place::Projection(p) = place {
                    let projection = self.projections[p as usize];
                    stack.extend(projection.kind.operands());
                    place = projection.base;
                }
                if let Place::Temporary(base) = place {
                    stack.push(base);
                }
            }
        }
        false
    }
}
