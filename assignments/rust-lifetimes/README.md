# Lifetime contracts

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-lifetimes/tests/) · [269 cases](../../validation/suite/rust-lifetimes/tests/manifest.json)

Build on [rust-moves](../rust-moves/README.md) to check lifetime contracts using the
canonical type and body facts. Use Rust 1.101.0, edition 2024, on Linux x86-64.

## Required implementation

Retain lifetime identity through type inference and typed bodies. Distinguish
`'static`, named bound parameters, inferred lifetimes and nested callable
binders. Apply function and nominal lifetime arguments without capturing a
nested binder or coupling independent call sites. Diagnose invalid parameter
names, arity, binding-time arguments and ambiguous return elision.

Elided reference inputs introduce independent parameters. A single eligible
input lifetime supplies an elided reference result. Preserve explicitly named
results and captured lifetimes in function-pointer types. Separate early-bound
function arguments from late-bound callable parameters; explicit arguments
cannot instantiate late-bound parameters. Lifetime-only aliases, structs and
enums retain their declared identities. Type/const generics and general traits
remain later assignments.

A method's [written receiver](../../validation/suite/rust-lifetimes/tests/spec/hosted-lifetimes-of-written-receivers/main.rs)
supplies its elided result only through a reference to something that names
`Self`, as in `self: &Rc<Self>`. The path of the impl's own struct counts as
`Self`, but an alias of it does not. `self: Held<'a>` holds no such reference, so
`fn pass(self: Held<'a>, other: &u32) -> &u32` returns a reference with the
lifetime of `other`. If [two references in the receiver](../../validation/suite/rust-lifetimes/tests/spec/hosted-receivers-without-self-references/main.rs)
hold `Self`, as in `self: &Rc<&Self>`, the result has no lifetime to take: reject it.

A method's type arguments can be written in part. In `names.collect::<Vec<_>>()`
[the `_` is inferred with its lifetimes](../../validation/suite/rust-lifetimes/tests/spec/hosted-turbofish-inferred-lifetime/main.rs).
A [written `'static`](../../validation/suite/rust-lifetimes/tests/spec/hosted-turbofish-static-reject/main.rs)
is not: hold the call's values to it.
A variable that gets the call's result has lifetimes of its own again.
`let mut all = Vec::<&'a str>::new();`
[accepts shorter borrows](../../validation/suite/rust-lifetimes/tests/spec/hosted-variables-shorten-written-lifetimes/main.rs),
as long as no later use needs a `Vec<&'a str>`. A `Cell<&'a str>` cannot shorten.

A [struct update](../../validation/suite/rust-lifetimes/tests/spec/contracts/record-update/) takes the
unwritten fields from the base value. Check their lifetimes against
the result. A replaced field supplies no borrow from the base. For
example, replacing the only reference in a record can change its
lifetime. An inherited reference still has to live long enough, and an
invariant field still requires the same lifetime.

Check only what control can reach. After `return`, `break`, `loop {}` without
a break, or a call whose result has no value,
[the rest requires nothing of lifetimes](../../validation/suite/rust-lifetimes/tests/spec/hosted-lifetimes-in-code-never-run/main.rs)
in a hosted program, except for the types and arguments that it writes. A place
of type `!` ends nothing until it is read. An assignment evaluates its value
before its place. `Err(e)?` may have no value, but
[its error leaves the function](../../validation/suite/rust-lifetimes/tests/spec/hosted-errors-that-only-return/main.rs):
require what the function's result needs of it.

In `let (kept, count);` the variables get their values later. Infer their
lifetimes [from all these values](../../validation/suite/rust-lifetimes/tests/spec/hosted-variables-that-patterns-declare/main.rs):
the type of a first one, `Entry::Empty`, may name none although `Entry` has a
lifetime parameter.
A path that names the whole type is another matter: in an
`impl<'a> Slot<&'a str>`, [`Self::Empty` is a `Slot<&'a str>`](../../validation/suite/rust-lifetimes/tests/spec/hosted-types-of-unit-variants/main.rs)
although it holds no text, and so is `<Self as Holds>::Slot::Empty`. Relate the
value to [that type](../../validation/suite/rust-lifetimes/tests/spec/hosted-types-of-unit-variants-reject/main.rs)
exactly. A [pattern](../../validation/suite/rust-lifetimes/tests/spec/hosted-types-of-unit-patterns-reject/main.rs)
with such a path needs a value whose type is a subtype of it.

Collect declared outlives bounds and well-formedness assumptions from signatures.
Function bounds may constrain a lifetime-only type, such as `&'a u8: 'b` or
`[&'a u8; 0]: 'b`. Decompose explicit type bounds through every referent and
structural component, including zero-length array elements. The subject must
also be well-formed; merely mentioning a type in a where-clause does not supply
its well-formedness assumptions. These predicates participate in early/late
lifetime classification and are checked when naming a function item, even when
the item is never called. Symbolic type parameters such as `T: 'a` remain rust-generics.
A function pointer may bind two independent lifetimes. A bound on
a lifetime introduced by `for<...>`, as in [this example](../../validation/suite/rust-lifetimes/tests/spec/binders/late-binder-reject.rs),
is invalid even in a function that nobody calls.

A local annotation creates requirements. It adds no assumptions. In
[`let _: &mut T = x;`](../../validation/suite/rust-lifetimes/tests/spec/binders/invariant-shared.rs), a reborrow
of `x` still requires the source lifetime to outlive the fresh borrow.
Discarding the result leaves that constraint in the listing.
An annotation may leave [a part open](../../validation/suite/rust-lifetimes/tests/spec/hosted-lifetimes-of-placeholders/main.rs).
If the `_` of `let found: Vec<_>` becomes a `&'a Name<'e>`, give each of the two
lifetimes a variable of its own. One variable for both would require `'a` to last
as long as `'e`.

Enforce nominal
bounds at uses; a type alias's own declared bounds are not enforced by the pinned
language profile. Infer nominal lifetime variance from typed fields. Shared
reference lifetimes can shorten; mutable referents are invariant. Function
parameters are contravariant and results covariant. Unsizing an array reference
to a slice preserves the element type's required relationships.

Attributes [may stand before every generic parameter](../../validation/suite/rust-lifetimes/tests/spec/hosted-attributed-parameters/main.rs),
those of a `for` binder too. Once configuration has removed the parameters
it disables, unwrap the others: a pass that skips an attributed parameter
loses its bounds, and with them the errors they stand for.

An [empty array](../../validation/suite/rust-lifetimes/tests/spec/hosted-empty-array-branches/main.rs) has
no elements that could constrain its element type's lifetimes. Give them
fresh ones in `if empty { &[] } else { list }`, so that the other branch
alone decides the lifetimes of the result.

An inferred [slice cursor](../../validation/suite/rust-lifetimes/tests/spec/contracts/slice-elements/binding.rs)
can take a shorter view of shared references in its elements. A call
with type `&mut &'a [&'a u8]` can use that local even when its initializer
has different outer and element lifetimes. The original slice must live
long enough, and a mutable reference supplied by the caller still has
an invariant referent.

An `if` or `match` can [select a shared slice](../../validation/suite/rust-lifetimes/tests/spec/contracts/slice-branches/)
whose elements borrow data with different lifetimes. Find a common
lifetime for those elements as well as for the slice, including when
one branch borrows an array. A returned element must fit the lifetime
of both sources. Keep mutable referents invariant.

In an [or-pattern](../../validation/suite/rust-lifetimes/tests/spec/contracts/alternative-bindings/read.rs),
a single binding may receive a reference from a different input in each
alternative. Its lifetime must fit every input. Returning the reference
can require an explicit outlives bound. Mutable referents remain invariant.

A record bound by value in a tuple pattern can take a shorter lifetime in
its new local. For example, after `let (_, mut field) = pair;`, assigning
a local borrow to `field.value` is valid if the record is covariant and
the borrow lasts through each use. An explicit lifetime annotation, an
invariant field, or returning that record can rule out the assignment
(`tests/spec/contracts/tuple-storage/`).

In an impl of `Label<'a>`, a [`Self` pattern](../../validation/suite/rust-lifetimes/tests/spec/hosted-self-patterns-name-lifetimes/main.rs)
names `'a`: the matched value must be a subtype of `Label<'a>`, and the bindings
have the types of that type's fields. This holds for the variants of an enum,
those without fields too, and for an alias such as `type Fixed = Label<'static>`.
The declaration's own name, as in `Label(text)`, leaves the lifetimes to inference.

An inferred array can hold records or enum values whose references have
different lifetimes. Choose a common element type that each input can
coerce to. Respect invariant fields and reject any return that would extend
a borrow ([array elements](../../validation/suite/rust-lifetimes/tests/spec/contracts/array-elements/)).
When an array begins with an [enum constructor](../../validation/suite/rust-lifetimes/tests/spec/contracts/array-elements/join-constructor.rs),
infer the common lifetime from all its elements. Returning this
[array](../../validation/suite/rust-lifetimes/tests/spec/contracts/array-elements/join-outlives.rs) with the first
argument's lifetime requires the other borrow to outlive it.

The same rule applies to [arrays of references](../../validation/suite/rust-lifetimes/tests/spec/contracts/reference-arrays/).
Even when every initial reference is static, an inferred element can
hold a shorter borrow later. Check the lifetime each write needs through
the uses of the array. A returned static reference must remain valid.

In `let first = [input]; let mut current = first;`, give the element
its own lifetime even when `input` is the only element. A subsequent
assignment to `current[0]` can need a shorter borrow. A new shared
borrow in `[&value]` already has an inferred lifetime.

A coercion is a directed requirement. Never repair an invalid return by merging
independent universal parameters or by adding the required relationship to the
assumptions. Instantiate higher-ranked source binders with fresh variables and
target binders with fresh placeholders. Reject a placeholder that escapes into
an older universe. Retain constraints from unused calls, casts and function
items as well as demanded return values.

The inputs of a closure
[imply bounds](../../validation/suite/rust-lifetimes/tests/spec/hosted-closure-inputs-that-imply-bounds/main.rs)
between its own lifetimes and those around it: `|line: &'a &str|` knows that
the text outlives `'a`. A variable around the closure has a lifetime that
can't name the text's. When the closure stores the text there, require of
every lifetime around the closure that the text outlives, here `'a`, that it
outlives the variable's.

A [function pointer can be cast](../../validation/suite/rust-lifetimes/tests/spec/hosted-function-pointer-casts/main.rs)
to a function pointer type with the same signature. Check the cast as this
coercion. It can rename a binder, choose a lifetime, or make a safe pointer
`unsafe`.

[A function that becomes a pointer or an object](../../validation/suite/rust-lifetimes/tests/spec/hosted-items-that-become-pointers/main.rs)
still depends on what its signature implies: `&'a &'b ()` among the inputs
makes `'b` outlive `'a`, and the pointer's type may choose lifetimes for which
that is false. Require the signature to be well formed at the lifetimes that
the pointer's type chooses. Require the clauses of associated types that it
applies (`type Pair<'a, 'b: 'a>`) for all of the function's own lifetimes.
Compare the pointer's type with the signature whose associated types have
their values, since `F::Text<'a>` names no lifetime until it is `&'a str`. An
array or a branch that joins two functions makes pointers of them too.

A function item [that proves `F: Fn() -> R`](../../validation/suite/rust-lifetimes/tests/spec/hosted-results-of-items-that-prove-bounds/main.rs)
gives `R` to somebody who relies on it. `R = PhantomData<&'b &'a ()>` says that
`'a` outlives `'b`, so require the result to be well formed at the lifetimes
chosen for the item. An associated type in the signature owes its clauses only
where it has a value: `T::View<'x>` of a parameter `T` stays as it is, and
`values.iter().map(T::view)` needs no `T: 'x`.

[Some uses of a trait have no name in the source](../../validation/suite/rust-lifetimes/tests/spec/hosted-implicit-uses-of-traits/main.rs):
the second read of a value uses `Copy`, a shared static uses `Sync`, and the
program uses `Termination` for the result of `main`. Check the lifetimes that
the implementation's clauses need there as you do for a call.

`impl<T> Kept for &'static T` meets `trait Kept: 'static` because its header
[implies `T: 'static`](../../validation/suite/rust-lifetimes/tests/spec/hosted-implementations-under-implied-bounds/main.rs).
A function with the clause `&'static T: Kept` relies on it, so whoever calls
that function has to prove it. Besides an implementation's own clauses, require
at each use what its trait and the supertraits say of the lifetimes that
`Self` outlives.

The methods of `impl<N: Field> Field for Cell<N>` are held to the trait's in
the same way, and `Self::Real` in a signature uses the implementation. Assume
there
[what the bounds of the parameters say](../../validation/suite/rust-lifetimes/tests/spec/hosted-contracts-under-trait-bounds/main.rs)
besides the written lifetime clauses: with `trait Field: 'static`, `N: Field`
is all it takes for `N: 'static`.

A caller takes the type behind `impl Lengthen<'a, 'b>`
[for well formed](../../validation/suite/rust-lifetimes/tests/spec/hosted-hidden-types-are-well-formed/main.rs).
The body may never write that type: `None` becomes an `Option<&'b &'a ()>`
because of the implementation it selects. Require each hidden type to be well
formed at the body that returns it.

An implementation's header implies the bounds of
[the types that it stands for](../../validation/suite/rust-lifetimes/tests/spec/hosted-headers-imply-what-types-are/main.rs),
not of the ones that it writes. In `Tag<<&'a &'b () as Forget>::Out>`, which is
`Tag<()>`, the reference is gone, and no use of the implementation proves that
`'b` outlives `'a`.

Use typed borrow-place provenance to bound references into local storage.
References into parameters' referents differ from references into the parameter
variables themselves. Static storage and eligible promoted constants have
persistent provenance. Promotion retains source evaluation, effects and runtime
checks. Its closed constant subset does not implement general const functions
or mutable constant memory (rust-constant-evaluation).

This assignment proves lifetime contracts. Intrabody last-use liveness, storage
expiry along control-flow paths, conflicting accesses and two-phase activation
belong to rust-borrow-checking. A successful contract view alone does not authorize LowIR
reference erasure. The executable pipeline must also consume rust-moves/rust-borrow-checking proofs.

For a function pointer stored through `&mut`, check which arguments must
share a lifetime. Compare [a permutation of the binder names](../../validation/suite/rust-lifetimes/tests/spec/binders/invariant-renamed.rs)
with [a different grouping of the same arguments](../../validation/suite/rust-lifetimes/tests/spec/binders/invariant-mismatch.rs).
Counting the lifetime parameters gives the same answer for both. Allow a
consistent renaming and preserve the sharing required by invariant storage.

Try passing a borrowed array to a function taking a slice. First write the
slice type on a local binding, then let the call supply it. In both versions,
check which borrow the result may outlive. Changing the annotation alone
should never make a reference to expired storage usable.

## Text contract

```text
rustgm --emit-regions [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
```

Use rust-procedural-lowering's input and output options. After checking the typed bodies
and lifetime contracts, begin the output with `regions-crate 1`. A source
error exits 1 with a diagnostic and no partial output.

Bodies follow contract construction order, including initializer and constructor
bodies, and begin `body N source=FILE:NODE`. Write the records below for each body.

- `  universal bN=gN` in body-parameter order.
- `  variable rN=gN` in ascending semantic inference identity order.
- `  region gN static|local` or `  region gN universal|variable universe=N`, in
  graph identity order. Static is g0; local-storage upper bound is g1.
- `  assume gLONGER:gSHORTER`, sorted numerically by the pair.
- `  require gLONGER:gSHORTER`, sorted numerically by the pair.

Body parameter indices are binder-local; semantic inference identities retain
crate allocation order. Graph identities are body-local. Nested callable
placeholders and their fresh variables appear as graph nodes with their own
universe, without masquerading as named body parameters. The `local` sentinel
is a contract upper bound, not a runtime CFG lifetime.

The edge records are the retained direct constraints, not a transitive closure.
Implicit reflexive and static requirements are omitted. Explicit assumptions
and distinct generated requirement occurrences retain their multiplicity;
identical edge lines are permitted. Every inference variable includes its local
availability requirement. Assumptions remain separate from requirements even
when their endpoints match. Do not use rendered text as semantic transport.

Each body ends `end-body`. The final line is
`eof bodies=N universals=N variables=N regions=N assumptions=N requirements=N`.
Count each retained graph node and edge occurrence. Emit records in the
specified order.

## Efficiency

Consume canonical type, variance, substitution and selected-conversion facts;
do not parse source again. Use bounded iterative graph propagation and cache
queries in their exact type/binder environment. Ordinary closed types should
avoid repeated walks. The contract graph caps retained nodes and edges at
1,000,000 per body and charges bounded propagation work. Sort the edge
records only for inspection.

## Run the tests

Run the rust-lifetimes test target from the repository root.

```sh
make validation FEATURES=rust-lifetimes
```

[The manifest](../../validation/suite/rust-lifetimes/tests/manifest.json) covers declarations, elision, outlives
bounds, variance, reference returns, callable binders, casts, and nominal
constraints. When writing additional cases, check that independent calls
produce distinct inference variables and that hidden placeholder lifetimes
stay inside their binders.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
