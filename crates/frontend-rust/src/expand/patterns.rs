//! Macro calls that an `expr` fragment brings into a pattern: `$name => ..`
//! for a call `stringify!(XX)`. The call stays an expression, and only its
//! output tells whether a pattern may be it: a literal, a negated one, or as
//! a range's bound a path (rustc's `lower_expr_within_pat`).

use super::{ExpandError, Pending, Session};
use crate::syntax::generated::literal_root;
use crate::syntax::{Kind, MacroPos, NodeId, PATTERN_EXPRESSION};

impl Session<'_> {
    /// Rejects output `root` of expansion `id` where a pattern takes only
    /// literals. (Another call there is asked with its own output.)
    pub(super) fn pattern_literal(
        &mut self,
        p: &Pending,
        id: u32,
        root: NodeId,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let ast = &self.c.krate.files[file as usize].ast;
        let Some(MacroPos::Literal { bound }) = ast.macro_pos(p.node) else {
            return Ok(());
        };
        let taken = match ast.node(root).kind {
            Kind::Macro { .. } => true,
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => bound,
            _ => literal_root(ast, root.index(), true),
        };
        if taken {
            return Ok(());
        }
        let at = ast.node(root).span.lo;
        Err(self.expansion_error(id, file, at, PATTERN_EXPRESSION.into()))
    }
}
