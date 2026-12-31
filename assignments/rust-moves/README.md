# Moves and initialization

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-moves/tests/) · [128 cases](../../validation/suite/rust-moves/tests/manifest.json)

Use the typed control flow and selections from [rust-pattern-matching](../rust-pattern-matching/README.md) to
check moves, definite initialization, and assignment permissions. Use Rust
1.101.0, edition 2024, on Linux x86-64. Later assignments check lifetimes,
loans, and destruction.

## Required implementation

Build sparse move paths from the typed body CFG. Classify each place read as
Copy or Move using canonical type obligations, then prove definite initialization
and assignment permissions across branches and loops. Never reconstruct places
from syntax spelling or from an inspection view. Lowering consumes the checked
body and retained facts; it cannot repeat or bypass this analysis.

A non-Copy read moves its selected value. Other disjoint fields remain usable;
reading the whole product requires all tracked fields to be initialized. A
mutable field can be reinitialized only while its parent structure exists.
Writing one field cannot manufacture an uninitialized or wholly moved parent.
Whole-value replacement reinitializes its tracked subtree. Physical layout and
zero size do not make a nominal type Copy.

An [array pattern without an initializer](../../validation/suite/rust-moves/tests/spec/initialization/late-array/)
can acquire its element type from later use of the binding. Infer that
type before checking the pattern. The binding is still uninitialized
until a write reaches it on every path.

An immutable local permits its first initialization once on each path. At a
join, definite initialization intersects predecessors and possible writes unite
them. A write after a possible earlier initialization is invalid even if another
path left the variable uninitialized. Storage entry/exit reset the local's state;
a local freshly declared inside a loop differs from a reused outer local.
Only reached blocks contribute, but rust-pattern-matching's imaginary ownership successors are
included even when executable lowering omits them.

The right operand of `&&` and `||` [runs on some paths only](../../validation/suite/rust-moves/tests/spec/hosted-assignments-in-lazy-conditions/main.rs).
In `if wanted && { found = parse(text); found.is_ok() } { found } else { .. }`,
`found` is initialized in the first arm and may not be in the second. Let each
operand of a condition branch to the arms. If the operands join in a `bool` that
the `if` tests, their paths are mixed.

The same facts decide `unused_mut`, a warning: a binding's `mut`
[that nothing needs](../../validation/suite/rust-moves/tests/spec/hosted-idle-mut/main.rs). It is needed if a
write may find the binding initialized, if a part of it is written, or if it is
borrowed mutably. A closure that does one of these to its own copy needs the
`mut` of the captured binding. Report no binding that is never written at all, or
whose name starts with `_`, and take the lint's level from the attributes around
the binding, those of its `let`, arm or parameter included.

Named value bindings move or copy. `_` does not move its place merely because
it appears in a let/match; any necessary projection evaluation still applies.
Ordinary indexing keeps an array indivisible for move tracking: a non-Copy value
cannot be moved through `a[i]`, including a literal index. Copy fields can be
read through indexing, and an initialized mutable array can be assigned through
it. rust-pattern-matching's selected constant indices and rest patterns can describe statically
disjoint moves. Overlapping selections share initialization bits. An empty
subarray reads/moves no elements, while eligibility to access its storage and
internal guard protection remain separate checks.

Struct updates read only fields not explicitly supplied. Temporary aggregates
also have move paths. Enum tag tests require the initialized input specified by
rust-pattern-matching; a surviving tag does not validate a partially moved payload. Guard views
are read-only, delay owning captures until success and cannot supply a non-Copy
move. Their existing protected-place/liveness proof runs with initialization.

A wildcard pattern does not bind the value. In
[the place case](../../validation/suite/rust-moves/tests/spec/moves/discard-place-valid.rs), the local
remains available. In [the call case](../../validation/suite/rust-moves/tests/spec/moves/discard-place-reject.rs),
the argument has already moved by the time the pattern discards the
return value.

An assignment moves its value into the place, so
[its type must be sized](../../validation/suite/rust-moves/tests/spec/hosted-assigned-values-have-a-size/main.rs):
`*place = *value` is refused for a slice, an object or a `T: ?Sized`, although
the place itself can be borrowed. A clause or a supertrait that implies
`Sized` allows it.

## Copy and Clone obligations

Cache closed-profile properties by canonical type. Scalars, function values,
raw pointer values and shared references have their builtin Copy/Clone rules;
mutable references do not. Checking a pointer/reference property does not walk
its referent or infer properties from layout. Tuples and arrays require eligible
elements, including arrays of length zero. Nominals require the appropriate
builtin derive hooks and all field obligations; `Copy` requires `Clone`.
Duplicate derives and invalid field obligations are diagnosed. Packed derived
`Clone` additionally requires Copy fields, including zero-sized fields.

These hooks establish properties; they do not implement general trait solving,
user impls, `.clone()` calls or procedural derive execution. Ordinary array
repeat expressions evaluate their operand once. Length zero still consumes a
non-Copy operand; length one needs no Copy bound; greater lengths require Copy
unless the operand is a named constant evaluated independently for each element.

`Copy` can hold [at some lifetimes only](../../validation/suite/rust-moves/tests/spec/hosted-copies-at-one-lifetime/main.rs),
as `impl Copy for Mark<'static>` and the clause
`<S as Serve<&'static str>>::Answer: Copy` state it. Whether a read copies its
value does not depend on lifetimes: a `Mark<'a>` is copied too. The region
check then requires `'a == 'static` of every copy: of a read place, of a name
that a pattern binds by value, of a closure's capture and of a repeated
element. Bindings of `let name = value` and parameters are the value itself.

Opaque incoming reference values can be classified for moves/copies when their
existing type facts suffice. This is not a reborrow, loan, outlives or alias proof.
Explicit reference operations and pending region constraints retain their
rust-lifetimes/rust-borrow-checking boundaries. Unsafe static writes, user destructors and generalized
trait behavior are not silently admitted by an ownership view.

## Text contract

```text
rustgm --emit-ownership [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
```

Use rust-procedural-lowering's input, configuration, and output options. Write the inspection
only after ownership checking succeeds. A source error exits 1 with a
diagnostic and no partial output. With `-o`, the destination opens before
compilation.

The view begins with `ownership-crate 1`. Bodies retain program order and begin
`body N source=FILE:NODE`. Write the following records in each body.

- `  path mN type=TYPE root=lN|vN`, optionally followed by ` parent=mN` and one
  of ` tuple-field=N`, ` nominal-field=N`, ` array-index=N` or
  ` subarray=START..END`; every path ends ` subtree=START..END`.
- `  use vN copy|move` for each selected read, in value order. Other values have
  no use record.
- `  block bN reachable=true|false` in block order, including imaginary proof
  reachability.

`lN` and `vN` refer to the typed body's locals and temporary values. Type/field
identities are the canonical semantic IDs established by the earlier stages.
Move-path IDs follow deterministic construction order. A subtree is a half-open
bit interval, not a byte offset or a range of path IDs. It includes the shallow
structure and selected descendants; unmentioned fields remain represented by
the parent's shallow state. Array overlap normalization may share subranges.

Each body ends `end-body`. The final line is
`eof bodies=N paths=N copies=N moves=N`. Counts include the checked bodies
and selected uses, even when
later executable code omits an imaginary path. Do not reparse this view as IR.

## Efficiency and limits

Use flat worklists and compact intervals. Retain only demanded field/index/rest
paths; do not enumerate an array from its declared length. Reuse cached Copy
queries and retain negative results without poisoning independent queries.
Initialization uses must-initialized/may-written bitsets and queues only
changed successors. Visit the queued blocks in reverse postorder, so that only
a loop brings a block back. Charge actual visited words, statements and joins.
The current profile permits at most 4,000,000 state words (64 MB of must/may
state) and 32,000,000 charged work units per body; exceeding a bound diagnoses
failure. Selected array partitions also cap retained boundaries at 1,000,000.
Internal guard liveness has its own bounded proof. Deep traversal and arena
cleanup must not recurse on source depth.

The inspection API retains per-body facts for rendering. Executable verification
runs the identical proof while releasing each body's inspection records before
lowering.

## Run the tests

Run the rust-moves test target from the repository root.

```sh
make validation FEATURES=rust-moves
```

[The manifest](../../validation/suite/rust-moves/tests/manifest.json) checks ownership views and executable
LowIR cases. Cases exercise initialization across branches and loops,
partial moves and field writes, struct updates, and guard captures. Use
the [rust-procedural-lowering backend procedure](../rust-procedural-lowering/README.md#run-the-tests-and-an-executable)
when running an executable case.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
