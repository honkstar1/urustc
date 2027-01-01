# Editions and attributes

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-editions/tests/) · [460 cases](../../validation/suite/rust-editions/tests/manifest.json)

> This lesson also runs programs over the original standard library. [Set up its sources](../rustgm.md#original-sources) first.

Complete Rust 2015, 2018, 2021, and 2024 behavior beyond the subset used
by [rust-crate-builds](../rust-crate-builds/README.md)'s selected crate graph. Extend the typed
attribute checks and diagnostic policies from [rust-library-bindings](../rust-library-bindings/README.md).
Features already required by an earlier library build belong to that
build's prerequisites.

## Edition behavior

Retain the edition of the source and each relevant macro token.
Apply edition-dependent rules to parsing, paths and preludes, fragment
matching, captures, and temporary destruction scopes. Check mixed-edition
macro and crate boundaries using the edition at the deciding location.
Whether `gen`, `async` or `dyn` is a keyword is decided
[by the crate that wrote the token](../../validation/suite/rust-editions/tests/spec/hosted-keywords-of-macro-crates/main.rs).
A macro of an edition 2021 crate may declare a variable `gen` in an edition 2024
crate, also in a `vec![..]` that it writes. Keep that decision with the token
each time it is the input of another macro. What the caller passes in keeps the
caller's edition.

From 2021 on, a trait object needs `dyn`, also
[as a generic argument](../../validation/suite/rust-editions/tests/spec/hosted-bare-objects-through-macros/main.rs)
as in `Box<Shape>`. The edition is that of the token where the type starts. In a
macro's `&$x`, this token is `$x` itself if it stands for a `path` or an `ident`.
A macro of a 2018 crate can therefore make a bare object of a trait in a 2024
crate. A `ty` and a `tt` keep the edition of the tokens that the caller wrote.

Preserve the library attribute `#[rustc_deprecated_safe_2024(...)]` in
the declaration metadata. Before 2024 a direct call to a marked item such
as `std::env::set_var` is allowed in safe code. From 2024 on, require an
unsafe context. An unsafe function pointer requires an unsafe context in
every edition. Use the call site's edition even if the library came from
a prebuilt sysroot or the item was renamed on import.
Before 2018 a leading `::` names the crate root, as `crate::` does, and a
visibility restriction path that does not start with `crate`, `self` or
`super` is crate-relative too. That root holds the crate's `extern crate`
items and the injected standard library. Later editions read `::name` as
a crate name.
Before 2021 a non-move closure borrows each binding it names whole. That
changes which places it borrows, not the lifetime of a result it
reborrows through a captured shared reference.

## Attributes and diagnostics

Validate the placement, form, owner, and required permissions of retained
attributes. `unsafe(...)` belongs only to those that can break a program, such as
`no_mangle` and `link_section`. Refuse it around
[any other attribute](../../validation/suite/rust-editions/tests/spec/hosted-unsafe-attributes/main.rs),
a derive, a tool's attribute or one on a statement included. Separate documentation and advisory metadata from attributes
that change semantic eligibility. For example, a primitive documentation
label describes a constant such as `const _: () = ();` and leaves the type namespace and body checks
unchanged.

Extend [rust-library-bindings's source library diagnostics](../rust-library-bindings/README.md#source-declarations)
to the remaining attribute and edition cases. Carry scoped lint levels and
expectations through expansion, imports, and checked bodies. Associate
deprecation and visibility events with their actual source or import.
Report unmet expectations after their scope has completed.
Report nothing where your lint does not look: a compiler that does not search for
unused fields or traits cannot tell whether [an expectation there](../../validation/suite/rust-editions/tests/spec/hosted-uncovered-expectations/main.rs)
held. The same goes for a [group of lints](../../validation/suite/rust-editions/tests/spec/hosted-expected-groups/main.rs)
if some of them are missing.
A lint cap can suppress optional diagnostics.
Hard errors and semantic checks still apply.

For an explicit `dead_code` request, start from the entry point, public
items and native exports. Follow references to free functions, constants
and statics. A cycle of private helpers can remain unused even if they
call each other. Distinguish the variants of an enum and keep each lint
expectation attached to the item that declared it. In the
[cycle example](../../validation/suite/rust-editions/tests/spec/hosted-dead-code/cycle.rs), enabling
`--cfg reachable` makes both functions live and leaves the crate's
expectation unfulfilled.

Do not report an unused item inside another unused item, even if the
outer name begins with `_` or its lint is allowed. The [inner expectation](../../validation/suite/rust-editions/tests/spec/hosted-dead-code/nested.rs)
holds all the same since Rust 1.100: the item is dead, and only its report
is left out. A nested module or an unnamed constant remains live. For `non_camel_case_types`, check the [declared type name](../../validation/suite/rust-editions/tests/spec/hosted-type-names/naming.rs)
before deciding whether its expectation was fulfilled.

The installed compiler warns about type names by default. For a typed
listing, request this lint explicitly. Point to the name, including a
raw identifier's `r#` prefix. Check [type parameters and associated types](../../validation/suite/rust-editions/tests/spec/type-names/trait-parameters.rs)
where they are declared. The [trait implementation](../../validation/suite/rust-editions/tests/spec/type-names/associated.rs)
repeats a required name, and a built-in derive reuses the item's type
parameters. Neither introduces a second naming warning. A parameter can
[fulfill its owner's expectation](../../validation/suite/rust-editions/tests/spec/type-names/parameter-expect.rs).
When reporting an unfulfilled expectation on the installed command line,
point to the lint name inside `#[expect(...)]`.

Ignore leading and trailing underscores. Compare `X86_64` with `X86__64`
and `A_B`. Flag consecutive internal underscores and a separator next to
a cased letter. Flag a lowercase initial such as `é` in `étoile`. Georgian
Mkhedruli keeps its spelling in title case, so `აბ` is allowed.
The [spelling controls](../../validation/suite/rust-editions/tests/spec/type-names/repr-and-spelling.rs) also
show how `#[repr(C)]` exempts a type name. Keep checking the
[variants](../../validation/suite/rust-editions/tests/spec/type-names/variant-reject.rs) of that enum.
For a [macro-generated declaration](../../validation/suite/rust-editions/tests/spec/type-names/expanded.rs),
use the declaration's lint scope and trace each name to the token in
the invocation or the macro definition.

For an explicit `unreachable_code` request, keep three states while you type a
body: control may get here, it has left, and it has left and that is reported.
Join the states of what follows one another, and take what alternatives have in
common. Type each expression from the first state and join the one before it
afterwards. Then [the first part that control does not reach](../../validation/suite/rust-editions/tests/spec/hosted-unreached-parts/main.rs)
is the one to report: a statement, an operand, an arm, the body of an `if` or
`while`, or the operation itself if one of its operands left. For a call, point
to the name of the function. A cast is there to give `!` a type, and blocks,
branches and loops are more than their end, so do not report those for what
they hold. Keep the attributes of the reported part in scope, including those
introduced by a macro. A
[labelled break](../../validation/suite/rust-editions/tests/spec/hosted-unreachable/tail.rs) skips the tail
of its block, while the caller can still use the value of the block.
When configuration removes the break, the tail is reachable and the
expectation goes unfulfilled.

The first name of a path such as `#[rustfmt::skip]` can be a tool's: `clippy`,
`diagnostic`, `miri`, `rust_analyzer` or `rustfmt`. Leave the rest of the path and
its input to the tool, unless a [module, crate or type of that name](../../validation/suite/rust-editions/tests/spec/hosted-tool-attributes/main.rs)
is in scope. The path is then an ordinary one and must name an attribute macro. If
it does, Rust 1.101 rejects it as ambiguous with the tool's attribute. A lint
attribute accepts only lints of known tools.

`deprecated` follows [every use of a declaration](../../validation/suite/rust-editions/tests/spec/hosted-deprecated-uses/main.rs),
not only the paths and calls of a body: a type in a signature, a trait and its
associated type, a glob of a module, and a field where an expression selects it,
a struct expression sets it or a pattern matches it. A declaration inherits the
deprecation around it, and uses under the same one are exempt. What a derive
writes for a deprecated type is no use of it.

`missing_docs` and `unreachable_pub` ask what a public path leads to. A trait that
only `pub use path::Trait as _` gives is [exported all the same](../../validation/suite/rust-editions/tests/spec/hosted-exported-and-documented/main.rs):
nobody can name it, but a glob of that module brings its methods. Documentation
can be inside a function's body, too. When a macro call gives it, expand the
call even though nothing here reads the text. It may name a crate that the source
does not use elsewhere, a file that belongs in the list of inputs, or nothing at
all, which is an error.

`let _ = value` binds nothing, so it drops the value at once. For a lock that
is rarely meant: `let_underscore_lock` is an error by default. Look for a guard
of `Mutex` or `RwLock`, or a `Result` of taking one, at each part of a value
that a pattern [leaves without a name](../../validation/suite/rust-editions/tests/spec/hosted-lock-discards/main.rs),
also in an assignment such as `_ = table.read()`. `let_underscore_drop_guard` is
the same for `std::mem::DropGuard`.

`raw_borrows_via_references`, allowed by default, finds `&place as *const T`.
The reference promises more than a pointer needs, and `&raw const place` makes
none. The operand [has to be a place](../../validation/suite/rust-editions/tests/spec/hosted-reference-casts/main.rs):
a variable, a static, a field, an element or a dereference, also in parentheses.
The type has to be written as a pointer.

A macro in place of an expression may leave a `;` behind it. If the macro is the
crate's own, that is `semicolon_in_expressions_from_macros`, an error by default.
For a [macro of another crate](../../validation/suite/rust-editions/tests/spec/hosted-last-semicolons/main.rs),
which this one cannot change, `semicolon_in_expressions_from_non_local_macros`
warns. Go by the crate that the macro is declared in, not by who wrote the `;`.

A `cfg_select!` can have [branches that no configuration takes](../../validation/suite/rust-editions/tests/spec/hosted-select-branches/main.rs).
Report each as `unreachable_cfg_select_predicates`, a lint of the group
`unused`. After `_` or `true` that is every branch. Otherwise look only at
options without a value and at `not` of one: a branch that asks for an option
again is never taken, and neither is any after an option and its negation.
Every branch [has to parse](../../validation/suite/rust-editions/tests/spec/hosted-untaken-branches-parse/main.rs), but names are
looked up only in the one that is taken.

Some names are [closed to a stable crate](../../validation/suite/rust-editions/tests/spec/hosted-unstable-names/main.rs)
wherever it writes them:

- A configuration option that belongs to a feature, such as `overflow_checks`,
  is an error in `cfg`, `cfg_attr` and `cfg!`, whether it is set or not. The
  crate's own `#![feature]` opens it, also for the attributes of its root.
- A foreign item whose linker name starts with `llvm.` needs
  `link_llvm_intrinsics`.
- An item of the library is unstable if its attribute says so. An item without
  one is as unstable as the nearest module, type or block around it that has
  one: no function of `core::intrinsics` has its own. The rule covers macros,
  by their path or in a `use`, and a glob of an unstable module.
- `transmute`, `copy`, `copy_nonoverlapping` and `write_bytes` are stable in
  `mem` and `ptr`. A path to them through `core::intrinsics` reports
  `unstable_imports`, an error that a lint attribute can lower. What counts
  is the module, not its spelling: `use core as c;` changes nothing, and a
  module of the crate's own may have the name.

`arithmetic_overflow` and `unconditional_panic` are errors by default. They
find an operation that overflows or panics each time it runs, in a body
that has passed the borrow checker. Walk its control-flow graph from the
entry, visit a block once, and keep what is known of each value:

- A number, `bool` or `char` that the program writes, a constant, and what
  an operation makes of those. A tuple, struct or array is known by its
  parts. For a cast from a float to an integer, take the nearest value that
  the integer type has, and zero for a NaN.
- A [computed constant](../../validation/suite/rust-editions/tests/spec/hosted-known-computed-values/main.rs),
  such as one that calls a function, may have no value yet. Let the bodies
  that ask for one wait until the constants are evaluated. Without the value
  you would also visit the side that `if WIDE` does not take, and refuse a
  valid program.
- A local that is assigned once has that value wherever it is read. One that
  is assigned again has it until its block ends, and a block ends at a call.
  Stop following a local that is borrowed, since its value may change
  through the reference.
- Of a branch on a known condition, visit only the side it takes. The other
  side of `if WIDTH > 32` may hold a shift that is too wide.

Then `10 % count` with `count` 0, `days[3]` of an array of three, and
`value << 16` of a `u16` have only one outcome. The
[known panics](../../validation/suite/rust-editions/tests/spec/hosted-known-panics/main.rs) mark
each operation to find with an expectation; the rest of the program must
compile without one. A generic body, a slice's length and a parameter tell
nothing. For an operator that a macro of another crate writes, report
nothing.

## Tool surface

Use the compiler's edition option and the crate graph's per-crate
configuration. Use the existing typed inspection and LowIR modes to
compare edition-dependent results. The pinned Rust Reference describes
[attributes](../../validation/suite/rust-course/reference/src/attributes.md).

## Check your implementation

Compare a warning with the corresponding `#[expect]`. Check which source
location triggered the lint and whether the expectation was fulfilled.
If the typed listings differ, compare the receiver type, selected method,
dereferences and borrow at the first differing expression. Recheck a
method on a captured receiver as a control.

Repeat the lint check on a declaration imported from metadata. Its
definition may have no span in the local file. Rebuild a small rust-proc-macro-host host
and check that each reported span names the right input file.

Compare the [2018 token pair](../../validation/suite/rust-editions/tests/spec/edition-tokens/reserved-string-2018-joint.rs)
with [2021](../../validation/suite/rust-editions/tests/spec/edition-tokens/reserved-string-2021-joint.rs). The
source edition determines when an unknown prefix is reserved. Diagnose
it before choosing a macro rule, even when the matcher accepts either
token. Inserting a space keeps the two tokens separate in both editions.
From 2021 on `k#fn` is one token, and an experimental one. Refuse it where you
[read the file](../../validation/suite/rust-editions/tests/spec/hosted-forced-keywords/main.rs),
as no later step may see the input of a macro or an item that `cfg` removes.

Use paired programs that differ only in edition or attribute placement.
Cover capture, drop scope, macro fragments, inherited lint levels,
and expected diagnostics. Check cases with disabled syntax, imported
bindings, and actual macro allowances. Run executable examples when the
edition changes evaluation or destruction behavior.

Run `make validation FEATURES=rust-editions`. The suite checks typed output, diagnostics and
native execution. The [hosted edition graph](../../validation/suite/rust-editions/tests/hosted-editions.json)
compiles crates of all four editions over original std and declares the
output of their program. The program observes array method
dispatch, macro fragment and token origins, closure captures and `if let`
temporary destruction.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
