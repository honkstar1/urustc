//! What is known of a variable's class besides its kind: that its type is
//! sized, that a diverging expression was coerced to it, or that it is only
//! guessed.

use super::super::adt::Adts;
use super::super::generics::ParamDecl;
use super::super::tails;
use super::super::ty::Types;
use super::{Infer, T, VarKind, View};

impl Infer {
    /// Marks the variable as the target of a never coercion.
    pub fn mark_diverging(&mut self, t: T) {
        if let View::Var(var) = self.view_shallow_var(t) {
            let root = self.root(var);
            self.save(root);
            self.vars[root as usize].diverging = true;
            self.has_diverging = true;
        }
    }

    /// The undecided variables that a never coercion targets, each class by
    /// its root: `!` once the defaults apply.
    pub fn open_diverging(&mut self) -> Vec<u32> {
        let mut open = Vec::new();
        if !self.has_diverging {
            return open;
        }
        for var in 0..self.vars.len() as u32 {
            let of = &self.vars[var as usize];
            let undecided = of.kind == VarKind::General && of.value.is_none();
            if of.diverging && undecided && self.root(var) == var {
                open.push(var);
            }
        }
        open
    }

    /// Notes that `t`, if unknown yet, will be a sized type: a local's or a
    /// tuple element's.
    pub fn mark_sized(&mut self, t: T) {
        if let View::Var(var) = self.view_shallow_var(t) {
            let root = self.root(var);
            self.save(root);
            self.vars[root as usize].sized = true;
        }
    }

    /// A variable for a call's type argument that must be sized.
    fn new_sized_var(&mut self) -> T {
        let t = self.new_var(VarKind::General);
        if let Some(var) = self.vars.last_mut() {
            var.sized = true;
        }
        t
    }

    /// A variable for the argument of parameter `param`.
    pub fn param_var(&mut self, types: &Types, adts: &Adts, param: &ParamDecl) -> T {
        // (The type of a parameter without `?Sized` says so itself.)
        let sized = match types.is_sized(param.term) {
            true => !param.is_const(),
            false => tails::sized_param(types, adts, param.def),
        };
        self.new_var_sized(sized)
    }

    /// A variable for a type argument, which must be sized if `sized`.
    pub fn new_var_sized(&mut self, sized: bool) -> T {
        match sized {
            true => self.new_sized_var(),
            false => self.new_var(VarKind::General),
        }
    }

    /// Whether `t` is an unbound variable of a sized type
    /// ([`Infer::new_sized_var`], [`Infer::mark_sized`]).
    pub fn is_sized_var(&mut self, t: T) -> bool {
        match self.view_shallow_var(t) {
            View::Var(var) => {
                let root = self.root(var);
                self.vars[root as usize].sized
            }
            _ => false,
        }
    }

    /// What is known of unbound variable `var` beside its kind.
    pub fn var_marks(&mut self, var: u32) -> u32 {
        let root = self.root(var);
        let var = &self.vars[root as usize];
        u32::from(var.sized) | u32::from(var.diverging) << 1
    }

    /// Whether `t` is an unbound variable that a never coercion targets.
    pub fn is_diverging(&mut self, t: T) -> bool {
        match self.view_shallow_var(t) {
            View::Var(var) => {
                let root = self.root(var);
                self.vars[root as usize].diverging
            }
            _ => false,
        }
    }

    /// Notes that `t`, unknown before, is what the other operand of an
    /// operator is: the operator's trait may take another type, so a bound
    /// it must meet decides nothing yet.
    pub fn guess(&mut self, t: T) {
        if let Some(root) = self.var_root(t) {
            self.save(root);
            self.vars[root as usize].guessed = true;
        }
    }

    /// Whether `var`'s class was guessed ([`Infer::guess`]).
    pub fn is_guessed(&mut self, var: u32) -> bool {
        let root = self.root(var);
        self.vars[root as usize].guessed
    }
}
