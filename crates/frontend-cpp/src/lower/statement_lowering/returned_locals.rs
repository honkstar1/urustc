//! Finds the locals that are built directly in a function's result object.
//!
//! A local may be one when every return that its scope holds after its
//! declaration names it: wherever one of them is reached, and while the local
//! lives, nothing else needs the result object.

use super::*;

/// A local in scope that has the type of the result.
struct Candidate<'u> {
    local: GraphRef<'u, Entity>,
    returned: bool,
    /// A return in its scope gives something else.
    other: bool,
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(in super::super) fn is_returned_local(&self, local: &Entity) -> bool {
        self.returned_locals_.find(ptr::from_ref(local).cast()) != PointerMap::kMissing
    }

    /// Notes the locals of `body`, whose function returns a class in memory.
    pub(in super::super) fn find_returned_locals(
        &self,
        body: Node<'u, Stmt>,
    ) -> Result<(), EmissionFailure> {
        let result = self.function().must().base.r#type.get().must();
        let result = result.canonical_type().element_type().must();
        let mut live = Vec::new();
        self.scan_returns(body, result.unqualified_type(), &mut live)
    }

    fn scan_returns(
        &self,
        stmt: Node<'u, Stmt>,
        result: &'u Type,
        live: &mut Vec<Candidate<'u>>,
    ) -> Result<(), EmissionFailure> {
        let stmt = Unlabeled(stmt);
        crate::compat::cpp_try!(self.check_stack(stmt.location));
        let scope = live.len();
        match stmt.kind {
            StmtKind::Compound => {
                for item in stmt.cast::<CompoundStmt>().get().items.iter() {
                    crate::compat::cpp_try!(self.scan_returns(item, result, live));
                }
            }
            StmtKind::Ambiguous => {
                let reading = AmbiguousStmt::reading(stmt.cast::<AmbiguousStmt>());
                return self.scan_returns(reading, result, live);
            }
            // What this declares stays in scope after the statement.
            StmtKind::Declaration => {
                let declaration = stmt.cast::<DeclarationStmt>().get().declaration.get();
                return Self::scan_declaration(declaration.must(), result, live);
            }
            StmtKind::Return => {
                let value = stmt.cast::<ValueStmt>().get().value.get();
                let named = value
                    .map(WithoutParentheses)
                    .filter(|value| value.kind == ExprKind::Id)
                    .and_then(|value| value.get().facts.get()?.entity.get());
                for candidate in live {
                    if named.is_some_and(|named| ptr::eq(named, candidate.local.get())) {
                        candidate.returned = true;
                    } else {
                        candidate.other = true;
                    }
                }
                return Ok(());
            }
            StmtKind::If => {
                let branch = stmt.cast::<IfStmt>();
                if let Some(condition) = branch.get().condition.declaration.get() {
                    Self::scan_binding(condition.get().declared.get(), result, live)?;
                }
                if !LiveThen(branch.get()).is_null() {
                    let taken = branch.get().then_branch.get().must();
                    crate::compat::cpp_try!(self.scan_branch(taken, result, live));
                }
                if !LiveElse(branch.get()).is_null() {
                    let taken = branch.get().else_branch.get().must();
                    crate::compat::cpp_try!(self.scan_branch(taken, result, live));
                }
            }
            StmtKind::SehTry => {
                let attempt = stmt.cast::<SehTryStmt>().get();
                crate::compat::cpp_try!(self.scan_branch(attempt.body.get().must(), result, live));
                if let Some(handler) = attempt.handler.get() {
                    crate::compat::cpp_try!(self.scan_branch(handler, result, live));
                }
            }
            StmtKind::Try => {
                let attempt = stmt.cast::<TryStmt>();
                let body = attempt.get().body.get().must().upcast();
                crate::compat::cpp_try!(self.scan_branch(body, result, live));
                for handler in attempt.get().handlers.iter() {
                    let body = handler.body.get().must().upcast();
                    crate::compat::cpp_try!(self.scan_branch(body, result, live));
                }
            }
            StmtKind::While | StmtKind::Switch => {
                let lp = stmt.cast::<ConditionalLoopStmt>();
                if let Some(condition) = lp.get().condition.declaration.get() {
                    Self::scan_binding(condition.get().declared.get(), result, live)?;
                }
                crate::compat::cpp_try!(self.scan_branch(lp.get().body.get().must(), result, live));
            }
            StmtKind::Do => {
                let body = stmt.cast::<DoStmt>().get().body.get().must();
                crate::compat::cpp_try!(self.scan_branch(body, result, live));
            }
            StmtKind::For => {
                let lp = stmt.cast::<ForStmt>();
                if let Some(declaration) = lp.get().init_declaration.get() {
                    crate::compat::cpp_try!(Self::scan_declaration(declaration, result, live));
                }
                if let Some(condition) = lp.get().condition.get()
                    && let Some(declaration) = condition.get().declaration.get()
                {
                    Self::scan_binding(declaration.get().declared.get(), result, live)?;
                }
                let body = lp.get().body.get().must();
                crate::compat::cpp_try!(self.scan_branch(body, result, live));
            }
            StmtKind::RangeFor => {
                let lp = stmt.cast::<RangeForStmt>();
                let facts = lp.get().facts.get().must();
                Self::scan_binding(facts.declaration.declared.get(), result, live)?;
                let body = lp.get().body.get().must();
                crate::compat::cpp_try!(self.scan_branch(body, result, live));
            }
            _ => return Ok(()),
        }
        self.leave_returns(live, scope)
    }

    /// A substatement, which is a scope of its own even without braces.
    fn scan_branch(
        &self,
        stmt: Node<'u, Stmt>,
        result: &'u Type,
        live: &mut Vec<Candidate<'u>>,
    ) -> Result<(), EmissionFailure> {
        let scope = live.len();
        crate::compat::cpp_try!(self.scan_returns(stmt, result, live));
        self.leave_returns(live, scope)
    }

    fn leave_returns(
        &self,
        live: &mut Vec<Candidate<'u>>,
        scope: usize,
    ) -> Result<(), EmissionFailure> {
        for candidate in live.drain(scope..) {
            if candidate.returned && !candidate.other {
                let local = ptr::from_ref(candidate.local.get()).cast();
                crate::compat::cpp_try!(self.returned_locals_.set(local, 1));
            }
        }
        Ok(())
    }

    fn scan_declaration(
        declaration: Node<'u, Decl>,
        result: &'u Type,
        live: &mut Vec<Candidate<'u>>,
    ) -> Result<(), EmissionFailure> {
        if let Some(simple) = declaration.downcast::<SimpleDecl>() {
            for init in simple.get().declarators.iter() {
                Self::scan_binding(init.declared.get(), result, live)?;
            }
        }
        Ok(())
    }

    fn scan_binding(
        binding: Option<&'u Binding>,
        result: &'u Type,
        live: &mut Vec<Candidate<'u>>,
    ) -> Result<(), EmissionFailure> {
        let Some(local) = binding.and_then(|binding| binding.entity.handle()) else {
            return Ok(());
        };
        let Some(variable) = local.downcast::<VariableEntity>() else {
            return Ok(());
        };
        let variable = variable.get();
        let ty = variable.base.r#type.get().must();
        if !ty.is_reference()
            && ty.cv & (kVolatile | kAtomic) == 0
            && ptr::eq(ty.unqualified_type(), result)
            && !variable.is_structured_binding()
            && !variable.is_static.get()
            && !variable.is_extern.get()
            && !variable.is_thread_local().get()
        {
            crate::compat::cpp_try!(vector::push(
                live,
                Candidate {
                    local,
                    returned: false,
                    other: false,
                },
            ));
        }
        Ok(())
    }
}
