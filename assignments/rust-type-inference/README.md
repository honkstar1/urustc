# Types and inference

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-type-inference/tests/) · [207 cases](../../validation/suite/rust-type-inference/tests/manifest.json)

Build on [rust-macro-expansion](../rust-macro-expansion/README.md) to elaborate types and infer the types of
scalar expressions and bodies. Use Rust 1.101.0, edition 2024, on Linux x86-64.

## Required implementation

Consume rust-macro-expansion's expanded, resolved syntax and publish canonical types and body
facts. Parse no source again. Use resolved declaration identities, decoded rust-literals
literals, compact type/term IDs, shared child lists and per-body constraint
storage. Intern typed structures; printed type names are never semantic keys.
Separate unification from coercion. Detect cyclic aliases and occurs-check
failures, and diagnose exhausted work budgets without recursion or panics.

The initial semantic profile covers nongeneric aliases, scalar functions,
constant/static annotations and initializer types. Canonical shapes include
unit/never, all primitive types, tuples, arrays/slices, references, raw pointers,
function-pointer signatures and distinct function items. Structural shapes can
exist without being usable: unused aliases are not eagerly rejected for
well-formedness obligations that Rust demands only at a use. Actual function
parameters/results and local bindings must be sized; a function-pointer type
can describe an unsized argument/result without itself being unsized.

Elaborate signature lifetime binders and elision using resolved lifetime
identities. Preserve binder depth, alpha-equivalence and function-item identity.
Elision considers the lifetimes written within each input parameter; it does
not discover hidden candidates by expanding aliases or traversing nested
function-pointer binders. Output-only function lifetime parameters, lifetime
bounds and generic aliases belong to later lifetime/generic contracts.

Body values in this assignment are numbers, booleans, characters, bytes, unit,
function items and function pointers. Type simple identifier/wildcard locals,
parenthesized and attributed expressions, plain blocks, `if`, `loop`, `while`,
labeled blocks, `break`, `continue`, return, known function calls, assignments,
scalar unary/binary operators and casts. Record control targets and selected
assignment places. Numeric shifts may have different integer operand types;
ordinary scalar arithmetic does not implicitly widen numeric types. Compound
assignments select the corresponding built-in operator. Iterator loops,
nontrivial patterns, aggregate values, methods and closures retain their later
owners even though their grammar was already parsed in rust-expressions/rust-items-and-patterns.

A reference can coerce while its referent is
[still an associated type](../../validation/suite/rust-type-inference/tests/spec/hosted-open-reference-coercions/main.rs)
of a pending obligation. Try to solve that obligation before the coercion
unifies the two referents. The value may dereference or unsize to the
expected type instead of having it. The obligation may belong to an earlier
statement: `let parts: Vec<_> = text.split('-').collect();` leaves the
[element type](../../validation/suite/rust-type-inference/tests/spec/hosted-stored-collection-element/main.rs)
to one that a later use of `&parts[1]` depends on.

A [recursive statement macro](../../validation/suite/rust-type-inference/tests/spec/expansion/recursive-statements.rs)
can generate a long sequence of assignments. Check each one in order
and retain its operator, even when the macro invokes itself on the
remaining tokens. An [empty final expansion](../../validation/suite/rust-type-inference/tests/spec/expansion/empty-tail.rs)
contributes no value. Keep the statements that preceded it.
The last expression left by configuration and expansion supplies the
block's value if it has no semicolon. Compare [nested expansions](../../validation/suite/rust-type-inference/tests/spec/expansion/spliced-tail.rs)
with a [terminated invocation](../../validation/suite/rust-type-inference/tests/spec/expansion/spliced-semicolon.rs).

Definite control transfer is separate from contextual value type. For example,
`fn f()->! { if loop {} {}; }` has a diverging statement and no tail value;
removing the semicolon leaves an explicit unit-valued `if` tail and is rejected.
Control-flow propagation respects short-circuit operators and each loop or
labeled block's own breaks. Ask of every construct whether
[control has left it](../../validation/suite/rust-type-inference/tests/spec/hosted-control-that-left/main.rs).
`break return 1` breaks nothing, so its loop never ends. A guard that leaves ends
its arm. A `for` loop evaluates its iterator before anything else, and a
destructuring assignment its value. The iterator stands outside the loop, so a
[label](../../validation/suite/rust-type-inference/tests/spec/hosted-labels-of-for-loops/main.rs)
before `for` belongs to no `if` or block in it. A constant block is a body of its
own: that it panics says nothing about the code around it. This transient
analysis does not enlarge retained node facts or replace the expression types
consumed by later phases.

Local annotations may contain `_`; item signatures may not. Concrete local
annotations share declaration elaboration, while incomplete shapes become
inference constraints. General, integer and floating variables are distinct.
Apply i32/f64 numeric defaults only after constraints. An unconstrained general
variable is an error, except at a site where `!` was coerced: there it becomes `!`.
A [float literal that must convert to an `f32`](../../validation/suite/rust-type-inference/tests/spec/hosted-single-precision-literals/main.rs)
is an `f32` itself. Look for `f32: From<T>` with an undecided float `T` among
the open obligations before applying the defaults. An `f16` would convert too,
and an `f64` would not. Report `float_literal_f32_fallback` at the literal.

A [prefix operator](../../validation/suite/rust-type-inference/tests/spec/hosted-open-unary-operands/main.rs) works on an open operand too, since Rust 1.101. Record
an obligation on `Neg` or `Not` and make the result that trait's `Output`. Once
the operand's type is known, a primitive type gives its own operation back.

The type `!` is an [operand like others](../../validation/suite/rust-type-inference/tests/spec/hosted-never-operands/main.rs). It converts to any type
in a cast, `==` and `<` compare two of them, and a method can be found on it.
The code after such an expression is unreachable but still needs its types.
`let x = return;` leaves the type of `x` open. If nothing says what it is before
`x.clone()`, then [the call is one on `!`](../../validation/suite/rust-type-inference/tests/spec/hosted-diverging-receivers/main.rs).
Report `method_call_on_diverging_infer_var` at the method's name.

The same holds for [the value beside a diverging one](../../validation/suite/rust-type-inference/tests/spec/hosted-types-beside-divergence/main.rs):
in `if done { return } else { make() };` nothing decides what the generic
`make` returns, and it is `!`. An element of a tuple that diverges is open too,
so that `(return, "a")` joins `(1, "b")`.

Coercions include never-to-expected-type and function-item reification at an
expected function-pointer type. Compatible different function items can join
in `if` expressions. So can [two instances of one function](../../validation/suite/rust-type-inference/tests/spec/hosted-item-joins/main.rs)
whose arguments bind different lifetimes, such as `size::<fn(&u8)>` and
`size::<fn(&'static u8)>`. An intrinsic such as `transmute` never becomes a
pointer. Propagate expected types through local initializers,
blocks, branches, returns, assignments and call arguments; in particular,
function-item loop results may require an explicit function-pointer expectation.
Coerce [each branch](../../validation/suite/rust-type-inference/tests/spec/hosted-branches-meet-expectation/main.rs) to the
expected type as soon as it is checked. What this decides is known in the next
branch, and the branches need no common type. If the expected type is written as
[an associated type](../../validation/suite/rust-type-inference/tests/spec/hosted-branches-meet-written-associated-types/main.rs),
normalize it before you check the first branch.

The type expected of a call's result says what the call expects of its
arguments: under `Option<&dyn Display>`, `Some(&5)` coerces the `&5`. Ignore it
where it would give an argument [a type that cannot exist](../../validation/suite/rust-type-inference/tests/spec/hosted-expected-unsized-arguments/main.rs).
For `fn listed<T>(cells: &Vec<RefCell<T>>) -> Box<T>` under `Box<dyn Display>`, a
`RefCell<dyn Display>` could exist, but a `Vec` cannot hold one, so the argument
decides `T` and the result is unsized. An expected type that is unsized
itself, such as `(u8, dyn Display)`, tells a value passed for it nothing.
Where it is a variable, let the pending clauses decide it first: in
[`serve(Echo, Request(Box::new("text")))`](../../validation/suite/rust-type-inference/tests/spec/hosted-expected-types-from-clauses/main.rs)
the only `Service<_>` of `Echo` says that the request holds a `Box<dyn Body>`.
Calling a trait method on an opaque `impl Trait` receiver or assuming the trait
on an unrelated type parameter must not stop a later call on a concrete receiver
from deciding its open input parameter before coercing arguments, nor may a
single blanket impl whose `where`-clauses bind that parameter leave it open
([concrete receivers after opaque calls](../../validation/suite/rust-type-inference/tests/spec/hosted-trait-inputs-after-opaque-receivers/main.rs)).

The bounds of an `impl Trait` result hold while its arguments are still open.
For `fn shelf<T>(..) -> impl Shelf<Slot: Holds<Thing = T>>`, what is removed
from [a slot of `shelf([7, 8, 9])`](../../validation/suite/rust-type-inference/tests/spec/hosted-bounds-of-open-results/main.rs)
is the `T`, and passing it as a `u8` decides the numbers. Look for bounds on the
associated type in its trait and in the declaration of the `impl Trait`. If
[two of them name the trait](../../validation/suite/rust-type-inference/tests/spec/hosted-two-bounds-of-open-results-reject/main.rs)
that a goal is about, take neither until the arguments are known, even if both
say the same. `IntoIterator` gives its `IntoIter` the bound `Iterator`, and
`IntoIter: ExactSizeIterator` is a second one.

Without an expected type, branches and array elements meet
[at the type of one of them](../../validation/suite/rust-type-inference/tests/spec/hosted-joins-move-their-own-type/main.rs).
A later value is coerced to the type so far or, if it cannot be, the earlier ones
are coerced to its type. Record an adjustment only for those that are coerced.
In `match c { 1 => pair, _ => slice }`, the coercion reborrows `pair: &mut [u8; 2]`
and the slice is moved. After [a slice or an object](../../validation/suite/rust-type-inference/tests/spec/hosted-later-elements-decide/main.rs)
the values may have other lengths and types again: `[&[0, 0], bytes, &[7]]` is an array of `&[u8]`,
and in `[&1, object, &"x"]` the `1` is an `i32` behind a `&dyn Debug`. What an outer `match` does to the value of an inner one is
an adjustment of the inner `match`, not of its arms.

The tail of a [borrowed block](../../validation/suite/rust-type-inference/tests/spec/hosted-borrowed-block-tails/main.rs) is no coercion site for the
borrow's target. With a parameter of type `&str`, `&{ String::new() }` makes a
`&String` first, and the borrow coerces. If the target is sized, its type does reach
the tail, where a `Box` of a closure becomes a `Box<dyn Fn()>`.
[The operators `?` and `.await`](../../validation/suite/rust-type-inference/tests/spec/hosted-borrowed-operator-values/main.rs)
stand for a `match`, so `&value?` and `&value.await` follow the same rule, as does the
value of a `break` in `&loop { .. }`. Under `&i32`, a `Box<i32>` that they give is an
error. Look for the end of a struct to tell whether it is sized: `Path` ends in a
slice.

Decide [the type of a scrutinee](../../validation/suite/rust-type-inference/tests/spec/hosted-open-scrutinees/main.rs)
before its arms, as that of a stored value. `NonNull::from(&data)` belongs to
one of several implementations until its argument picks one. An arm that
compares or converts what a pattern binds must see the result. So must the
body of a `for` loop: [what it goes over](../../validation/suite/rust-type-inference/tests/spec/hosted-open-loop-sources/main.rs)
is the argument of `into_iter`, and `[a, b].concat()` belongs to slices of slices
or of strings until its elements pick one.
Check [the patterns of all arms](../../validation/suite/rust-type-inference/tests/spec/hosted-later-patterns-decide/main.rs)
before any guard or body. In `match byte.into() { c if c.is_whitespace() => ..,
'-' => .. }`, the last pattern tells the first guard that `c` is a `char`.

Numeric conversions require `as`; boolean/character casts follow Rust's
restricted conversion set. Explicit function-item-to-function-pointer casts
check the signature. Other pointer casts and unsafe operations arrive later.
Check casts after the defaults. A cast does not decide an operand's types as a
coercion does: [`Box::new(|| 3) as Box<dyn Fn() -> u8>`](../../validation/suite/rust-type-inference/tests/spec/hosted-casts-after-fallback/main.rs)
meets a closure that returns an `i32`, and one that only panics returns `!`.
[A raw pointer's `_` or an operand that is still open](../../validation/suite/rust-type-inference/tests/spec/hosted-pointees-decided-later/main.rs)
is no error at the cast. The code after it can decide the type, as in
`&Vec::new() as *const _` where a `*const Vec<i32>` is expected.
[An address](../../validation/suite/rust-type-inference/tests/spec/hosted-pointers-from-addresses/main.rs)
has no pointee to give. The `_` in `0 as *const _` must be known when the cast is
checked, and the casts are checked in order, so a later cast cannot supply it.

A statement leaves behind [what its calls decide](../../validation/suite/rust-type-inference/tests/spec/hosted-statements-decide-later-coercions/main.rs).
After `parts.extend(vec![String::from("two")])`, the elements of `parts` are
`String`s, and `&parts[0]` coerces to a `&str` in the next statement. Work on
the calls' open obligations at the end of each expression statement. An
operator with an operand that is still open can wait.

A bound such as `M: for<'a> Service<Stream<'a>>` covers
[a value whose lifetime is not known yet](../../validation/suite/rust-type-inference/tests/spec/hosted-literals-of-quantified-services/main.rs).
In `service.call(Stream { io: &io })`, the literal decides the type `Stream` and
leaves its lifetime to the region check. Find the call's associated types
without waiting for it. The outcome must not depend on whether a struct
literal, a tuple constructor or a unit variant made the value.

Assignments can decide [the type of a pattern](../../validation/suite/rust-type-inference/tests/spec/hosted-uninitialized-patterns/main.rs)
that has neither a type nor an initializer. Check at the end of the body that
this type is well formed: after `let (ref a, b);`, an assignment of a `&str` to
`a` makes the tuple `(str, _)`, which is an error at the pattern.

Materialize scalar literal bits using the inferred target type. The course
profile uses the default rejection of out-of-range integer/float literals.
Grouped negative signed-minimum literals are valid; retain their unary-literal
exception for later overflow lowering. Round floating literals directly to
their selected IEEE width. Uses of `f16` and `f128` require their source
feature or an actual macro allowance for the literal. Preserve selected
operations, call signatures,
coercion targets, directed region requirements and initializer identities as typed facts
for later phases.

## Phase boundaries

This view checks types, not complete Rust program validity. rust-moves owns definite
initialization and binding write permissions; rust-lifetimes/rust-borrow-checking own lifetime contracts
and borrow/region proofs; rust-constant-evaluation owns constant-expression validity; rust-unsafe-semantics owns
unsafe access. Retain the facts those phases need and leave their obligations pending.
The `boundary/` fixtures show programs that can pass this type inspection
and later receive a diagnostic in the phase that owns the check.

Directed region coercions and genuine equality obligations are retained with
the body identity. A coercion must not equate unrelated signature lifetimes. Reference borrowing,
dereferencing, coercion variance and lifetime-polymorphic calls require later
contracts. Text literals and aggregate expressions require their later value
and layout semantics. Foreign/async signatures, generic types, associated
methods and general lint-attribute interpretation are outside this profile.
rust-procedural-lowering adds runtime arithmetic checks. rust-constant-evaluation checks constant expressions,
including whether an initializer may call a particular function.

## Command-line interface

```text
rustgm --emit-types [--cfg OPTION]... [--crate-name NAME] [--edition=2024] [-o OUTPUT] [SOURCE|-]
```

Use the rust-macro-expansion pipeline for file loading, configuration, expansion, hygiene,
includes, and name resolution. A successful run exits 0 with empty standard
error. On a source error, exit 1 with empty standard output and rust-macro-expansion's
`ERROR: file FILE: OFFSET: MESSAGE` diagnostic, including expansion
locations where applicable. With `-o`, the compiler opens the destination
before compilation.

## Text vocabulary

The version line is `typed-crate 1`. Records are LF-terminated with decimal
IDs and no trailing spaces. Canonical types precede definition, function,
initializer, pending-region and node records. Type IDs reflect deterministic
canonical construction; definition and source-node IDs are rust-macro-expansion identities.
Definitions are ordered by ID; node facts by file ID, then node ID. Per-node
scalar, operation and adjustment records immediately follow their node record.
Unused type slots on syntax nodes are omitted. Shared canonical types have one
record; equivalent spelling does not create another type.

The first type records are `type 0 never`, `type 1 tuple []`, then primitives
in this order: bool, char, str, i8, i16, i32, i64, i128, isize, u8, u16, u32,
u64, u128, usize, f32, f64, f16, f128. Use `type ID primitive NAME` for
these types. The records below describe subsequent types.

```text
type ID tuple [CHILD,...]
type ID array element=TYPE length=COUNT
type ID slice element=TYPE
type ID pointer mutable=BOOL pointee=TYPE
type ID reference mutable=BOOL region=REGION referent=TYPE
type ID function binders=COUNT parameters=[TYPE,...] result=TYPE unsafe=BOOL
type ID function-item def=DEFINITION signature=TYPE
```

A region is `static`, `bound:DEPTH:INDEX`, or `region:ID`. Type lists contain
commas without spaces. Definition names use the common deterministic byte
quoting: printable ASCII, escaped quote/backslash/newline/CR/tab and lowercase
`\xNN` for other bytes. The remaining forms are:

```text
def ID type=TYPE name="NAME" [source=FILE:NODE]
function def=ID source=FILE:NODE signature=TYPE body=FILE:NODE
initializer KIND def=ID type=TYPE source=FILE:NODE value=FILE:NODE
region-equal body=FILE:NODE left=REGION right=REGION
region-var region:N body=FILE:NODE source=FILE:NODE origin=ORIGIN pending
region-coercion body=FILE:NODE source=FILE:NODE actual=TYPE expected=TYPE kind=KIND pending
region-outlives body=FILE:NODE source=FILE:NODE longer=REGION shorter=REGION pending
node FILE:NODE type=TYPE span=START:END [binding=DEFINITION] [control=FILE:NODE]
scalar FILE:NODE KIND VALUE
operation FILE:NODE DETAILS
adjustment FILE:NODE KIND target=TYPE
eof types=N definitions=N nodes=N functions=N initializers=N
```

Pending region variables are numbered from one within their body's numbering
unit. A function or initializer shares a unit with nested bodies in the same
inference graph. Compare a pending region ID within its unit, which is
identified through the `body` on its record. The same number in unrelated
units names distinct regions. Origins are
`annotation`, `inference`, `item-argument`, `call-argument`, `universal-alias`,
`expression-borrow`, `pattern-borrow` or `pattern-input`. Coercion kinds are
`never`, `function-pointer`, `array-to-slice`, `reborrow` and `same-shape`.
These are obligations, not successful lifetime proofs; rust-lifetimes checks them.

Bracketed optional fields above omit their brackets in actual output.
Initializer kinds are `const`, `static`, `static-mut`. Scalar forms are
`integer bits=0xHEX` (32 lowercase hex digits, zero-extended target bits),
`f16/f32/f64/f128 bits=0xHEX` (4/8/16/32 lowercase hex digits at the
selected width), `bool true|false`, or `char U+HEX` (6 uppercase digits).
Unary signs remain operations.

Operations are `unary NAME operand=TYPE literal=BOOL`,
`binary OP left=TYPE right=TYPE`, `cast KIND source=TYPE target=TYPE`,
`call signature=TYPE`, or
`assign def=ID operator=OP left=TYPE right=TYPE`. Unary names are `negate` and
`not`. Binary OP uses rust-expressions's typed punctuation name (`Plus`, `ShiftLeft`,
`EqualEqual`, etc.); assignment uses the underlying operator or `=` for plain
assignment. Cast kinds are `IntegerToInteger`, `IntegerToFloat`,
`FloatToInteger`, `FloatToFloat`, `BoolToInteger`, `CharToInteger`, `U8ToChar`,
and `FunctionPointer`. Adjustment kinds are `never`, `function-pointer` and
`equality`. An `equality` adjustment records the destination type when equality
depends on pending region obligations; it does not prove those obligations.

As a numbering check, duplicate a function that introduces a pending borrow.
The two region variables can both print as `region:1`. Resolve their uses
within the owning body even if your internal identifiers are global.

## Run the tests

Run the rust-type-inference test target from the repository root.

```sh
make validation FEATURES=rust-type-inference
```

[The manifest](../../validation/suite/rust-type-inference/tests/manifest.json) covers scalar inference, constraints,
aliases, control flow, lifetime elision, and phase boundaries. It includes an
occurs-check case that constrains a function-pointer parameter to contain
its own type. Keep canonical types and operation facts available to rust-typed-bodies
and rust-procedural-lowering so they can build bodies and LowIR without repeating this work.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
