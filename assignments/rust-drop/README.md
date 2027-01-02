# Destruction

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-drop/tests/) · [228 cases](../../validation/suite/rust-drop/tests/manifest.json)

Extend [rust-borrow-checking](../rust-borrow-checking/README.md) to check and lower implicit destruction.
Use Rust 1.101.0, edition 2024, on Linux x86-64 with aborting panics.

## Required implementation

Extend checked Rust-to-LowIR lowering with implicit destruction. An initialized
value is destroyed when its drop scope ends or before an assignment overwrites
it. Moves transfer ownership without destroying the source. A partial move
leaves cleanup only for initialized remaining fields. A value that was never
initialized must not be destroyed. Check every typed body, including unused
functions, before allowing execution.

Recognize the language `Drop` trait by its resolved identity, including prelude,
qualified, imported, reexported and macro-generated paths. A user trait merely
named `Drop` is a different trait. Support implementations for concrete local
structs and enums, including lifetime parameters, aliases and explicit lifetime
bounds already supported by rust-lifetimes. Require exactly the applicable `drop` method,
a mutable reference receiver, unit result and the Rust calling convention.
Validate receiver lifetimes, implied bounds, duplicate implementations and the
incompatibility of `Copy` with custom destruction. An implementation cannot
specialize lifetimes or require stronger bounds than its target type.
Direct calls to or extraction of the destructor method are rejected. In a hosted
program, this holds for
[the destructors of the library's types](../../validation/suite/rust-drop/tests/spec/hosted-library-destructors-stay-automatic/main.rs)
and of a type parameter too: `list.drop()` would free the list twice. General
trait/inherent methods and type/const-generic instances remain rust-generics–rust-trait-solving work.

A custom destructor runs before automatic destruction of its fields. Struct
fields and tuple fields are destroyed in declaration order; enum cleanup uses
only the active variant's fields. Array elements are destroyed in increasing
index order, including zero-sized elements. A reference does not own or destroy
its referent. A zero-length array owns no elements, but an evaluated nonconstant
repeat operand still has its own cleanup obligation. An enclosing custom
`Drop` implementation forbids moving non-Copy fields out of that object;
whole-object moves, Copy reads, borrows and valid field replacement remain valid.
Enums implementing `Drop` cannot be cast to integers, even when fieldless.

Constant expressions must not destroy owned temporaries, including through
projection, update or an ordinary zero-length repeat. Check unexecuted branches
and preserve the pinned stable compiler's restriction on partially moved
constant temporaries. A constant can transfer a Drop value to its result.
Immutable static reads and references with static lifetime extension remain
valid; static extension is distinct from promotion. These rules apply to the
existing constant-expression subset, without enabling general const functions.

## Scopes, evaluation and loans

Follow the pinned Reference's [destruction rules](../../validation/suite/rust-course/reference/src/destructors.md).
Block locals drop in reverse declaration order, including declarations initialized
later. Bindings within a pattern use their declaration order; or-patterns take
that order from the first written alternative. Parameter bindings and remaining
parameter fields keep their specified ordering. Nested scopes exit from inside
out on normal completion, return, break and continue. Values transferred by a
return or break remain owned by their destination.

Retain temporary creation scopes and edition-2024 lifetime extension through
borrow, aggregate, constructor and block expressions. An ordinary call does not
acquire constructor-style lifetime extension. Do not promote values that need
destruction to permanent storage. Expression statements, unused temporaries,
partially consumed aggregates, match scrutinees, let-else failures, condition
chains and failed or retried guards must all use their actual cleanup scopes.

Drop a `super let` binding at its checked outer temporary boundary, rather
than the inner lexical block's exit. An extending labelled block can keep the
value through the enclosing binding's scope. An ordinary call does not
extend its argument temporaries beyond their usual temporary scope.
Temporary lifetime extension and cleanup ordering must agree: extending backing
storage while destroying its value early is incorrect.

A [borrowed array](../../validation/suite/rust-drop/tests/spec/temporaries/borrowed-arrays/drop-after-call.rs)
can contain values with destructors that read or change their referents.
For a parameter of type `&'a [Member<'a>]`, a call can finish using the
array before the end of the statement. Keep the references inside each
member live until its destructor runs. Reject a returned reference that
would still borrow the temporary array after that point.

The type of a value decides which lifetimes its destruction needs. A destructor
may use every lifetime and type parameter of its type, except
[those its `Drop` impl marks `#[may_dangle]`](../../validation/suite/rust-drop/tests/spec/hosted-may-dangle-lifetimes/main.rs),
a promise that only an `unsafe` impl can make. Then every field adds what its own
destruction needs. An [associated type that is not known](../../validation/suite/rust-drop/tests/spec/hosted-associated-types-in-destructors/main.rs),
as `S::Item<'a>`, may hide a destructor that uses `'a`, unless a clause of the
function says that it outlives `'static`. A type whose parts are all `Copy` needs
no destruction, but the elements of a vector of them still count. Use the clauses
of the function that destroys the value: a method knows nothing of its sibling's
`where S::Item<'a>: Copy`.

Where the associated type is known, ask that type. A `Cow<'a, Name<'a>>` may own a
`Name<'a>`, whose field may own a `String`: nothing in it needs `'a`, so
[the value may outlive what it borrows](../../validation/suite/rust-drop/tests/spec/hosted-owned-forms-in-owned-forms/main.rs).
Follow the owned forms through every level before you answer.
A `Peekable<Map<I, F>>` owns [what the closure `F` returned](../../validation/suite/rust-drop/tests/spec/hosted-closure-results-in-destructors/main.rs).
If that is a `Loud<'_>` with a destructor, the destruction needs its lifetime,
though no part of the value's type names it. Otherwise the destructor of `louds`
could read a string that is gone.
Look at each part of what is owned for itself. A waiting
[`Result<&'a str, Box<dyn Error>>`](../../validation/suite/rust-drop/tests/spec/hosted-destructors-by-associated-lifetimes/main.rs)
drops only the error, whose object is `'static`, so what `'a` borrows may
change before. A `Box<dyn Fn() + 'a>` in its place would need `'a`.

A value in a generic function can
[name a parameter and still hold known types](../../validation/suite/rust-drop/tests/spec/hosted-fields-that-name-parameters/main.rs).
`FlatMap<Iter<'a, T>, &'a [T; 2], F>` holds an `Option<<&'a [T; 2] as
IntoIterator>::IntoIter>`. The impl for `&'a [T; 2]` says that this is an
`Option<Iter<'a, T>>`, which needs no `'a`, whatever `F` is. What the function
assumes, as `I: Iterator<Item = usize>`, can decide such a type too.

Assignment evaluates its incoming value, destroys the initialized old destination
and then stores the replacement. Preserve projection evaluation and one-time
side effects. Reinitialization, conditional initialization and partial moves
require path-sensitive cleanup; loops must refresh the appropriate state.
Real successor edges can carry cleanup. Imaginary pattern proof edges must not
execute cleanup or become runtime branches.

A write such as `seen[3] = true` gives the place behind the box `seen` a state of
its own. If [only some ways move the box](../../validation/suite/rust-drop/tests/spec/hosted-boxes-written-in-part/main.rs)
after it, the others destroy what is behind it and then free the allocation.
Ask there, as you do for a field, whether the type needs destruction at all. A
`[bool; 256]` does not, so it has no glue to call and its box only an allocation.

Run initialization, storage, region and loan checking against the ordered cleanup
plan. Destructor uses can keep a loan live beyond the last ordinary read. Keep
ordinary use requirements distinct from destructor requirements. Whole moves
and defining replacement stores end the old owning value's obligation; partial
field moves preserve the containing value's lifetime requirements. Permit access
after a completed replacement only when no other live holder retains the old
loan. Reject early referent access, references to expired storage, incompatible
reborrows and invalid destructor field moves. An empty destructor body still
imposes its declared lifetime requirements.

The incoming value waits in a temporary while the old one is destroyed. Give the
temporary [lifetimes of its own](../../validation/suite/rust-drop/tests/spec/hosted-replacements-end-loans/main.rs),
also when branches, a loop or a constant supply the value, so that `slot = None`
ends the loan of a covariant `Guard<'a>`. If `'a` is invariant, both values have
the same lifetime. The temporary then keeps the old loan alive until the store,
and the destruction at the end of the scope keeps it after.

A [conditional move](../../validation/suite/rust-drop/tests/spec/loans/conditional-owner/taken.rs) ends
the original owner's cleanup obligation on the path that moves it.
If a function consumes the owner and drops it before returning, that
branch can use the referent again. The other branch still needs the loan
until cleanup. Moving the owner into a second local keeps the loan live
until that local is destroyed.
In `if ready && entry.finish()`, [the path is one through the condition](../../validation/suite/rust-drop/tests/spec/hosted-conditions-that-move-or-assign/main.rs).
Branch to the two arms from each operand of `&&`, `||` and `!`. If both operands
store a `bool` first and one test reads it, the first arm seems reachable with
`entry` still alive, and a variable that the right operand initializes seems
uninitialized there.
A [mutable reference to a slot](../../validation/suite/rust-drop/tests/spec/loans/conditional-owner/cursor.rs)
holding a copy of the borrow can expire before the write. Reject the
write when the [copy is read afterward](../../validation/suite/rust-drop/tests/spec/loans/conditional-owner/alias.rs).

## LowIR contract

Use rust-procedural-lowering's `rustgm --emit-lowir` interface and input/output options. Emit
LowIR after the destruction proof succeeds. A source error exits 1 with a
diagnostic and empty standard output. Implement the proof and lowering in
your Rust frontend.

In a [conditional initialization](../../validation/suite/rust-drop/tests/spec/counters/conditional.rs),
omit a redundant drop flag clear when another write to the same flag
follows in the same block. Storage-live events, other flag writes and
a store of an already evaluated value into a plain local can intervene.
Keep the clear across an operation that can observe it or unwind. Check
both paths by counting destructor calls.

Consume typed statement, cleanup and flag events; never reparse rendered proof
text. Shared destructor glue is emitted on demand as `rg.drop.N`, with one
pointer parameter and no result. `N` identifies the selected recipe in deterministic
construction order. Custom destructor bodies use the ordinary `rg.N` function
identity and receiver ABI. Block, slot, temporary, signature and global numbering
follow the existing deterministic LowIR writer. The checked program retains the
selected plans; an unproved candidate list cannot authorize lowering.

Flags start false and change at the selected initialization/consumption events.
Guard a whole contiguous array interval outside its counted element loop when
one condition covers the interval. Tag checks guard variant-specific field
cleanup. Reuse layout facts and field identities. Give zero-sized receivers
stable aligned backing. Implicit cleanup of a packed field copies it into aligned
storage before calling its glue; an ordinary unaligned source borrow stays invalid.

A `Stack<T>` can hold a `Box<Stack<T::Below>>`, and `T::Below` can lead back to
`T` [after some steps](../../validation/suite/rust-drop/tests/spec/hosted-drops-of-types-that-take-turns/main.rs).
Its types repeat, so it needs finitely many recipes, but the arguments as written
grow longer at each step: `<<T as Layer>::Below as Layer>::Below`. Compare normal
forms when you ask whether a type was met before. If the types themselves grow,
as `Endless<Vec<T>>` inside `Endless<T>` does, report an error.

One expression can destroy values of several types: in `pair.map(convert)`, a
`[Input; 2]` and a [`[Output; 2]`](../../validation/suite/rust-drop/tests/spec/hosted-array-map-drop-recipes/main.rs).
If you look up a recipe by the expression, compare the whole types too, lifetimes
aside. Both being arrays is not enough: the wrong destructor would run.

An `impl Trait` result makes this easy to miss: its opaque type does not say what
it hides. In `steps(item)?`, the
[error on its way out and the iterator](../../validation/suite/rust-drop/tests/spec/hosted-hidden-result-recipes/main.rs)
come from one expression, as do the result of `source(&5).steps(3)` and the
receiver that `steps(self, ..)` takes. Find the recipe, and a generic
destructor's instance, by the hidden type, never by the opaque type alone.
The borrow checker goes by the opaque type. For it a value of an unknown type is
destroyed at the end of its scope, and so is [what such a value makes](../../validation/suite/rust-drop/tests/spec/hosted-iterators-of-hidden-types/main.rs):
with `fn bytes(of: &[u8]) -> impl IntoIterator`, the iterator of `bytes(&list)`
[borrows `list` until then](../../validation/suite/rust-drop/tests/spec/hosted-iterators-of-hidden-types-reject/main.rs),
also if the hidden iterator has no destructor.

Earlier type and body inspection modes may expose pending destructor facts.
The rust-moves–rust-borrow-checking ownership, region and loan inspection modes retain their explicit
pending-destruction boundary; they do not inspect the completed rust-drop execution
plan. rust-drop's checked LowIR path provides that combined proof. Panic remains abort:
there is no unwinding cleanup, landing pad or exception ABI until rust-panic-unwinding. Standard
library destruction helpers, custom smart pointers, closures, unsized owned
values and async cleanup retain their later assignment owners.

## Efficiency

Parse once and consume retained typed facts. Use compact IDs, flat arenas,
sparse move paths/flags and iterative worklists. Share nominal recipes across
lifetime instantiations; do not confuse a layout representative with lifetime
arguments needed by the loan proof. Never enumerate array lengths during
analysis or emit one instruction sequence per element. Preserve zero-sized
runtime call counts even though their byte stride is zero.

Cap recipe query work at 1,000,000 steps, selected planning and
cleanup emission at 32,000,000 work units, and selected plan/recipe storage at
64 MB under their respective accounting. The ordered timeline caps at 4,000,000
points; rust-borrow-checking's storage/loan limits still apply. Release per-body proof scratch
promptly. Bodies with no runtime cleanup retain no execution event tape.
A block's join state covers the owned values it can hold, not every owned
local of its body, so a match whose hundreds of arms each bind and move owned
values plans within that cap.
When several returns see the same initialized fields of a local, they can
share a cleanup plan. Each return still runs its own cleanup. After another
field moves, only the fields that remain initialized may drop there
([shared cleanups](../../validation/suite/rust-drop/tests/spec/field-moves/shared-cleanups/)).
A moved field can retain a nonzero offset in that plan. Count only the
address calculation for such a step if it has no flag or destructor
([moved offsets](../../validation/suite/rust-drop/tests/spec/field-moves/shared-cleanups/moved-offsets.rs)).
The [same enum](../../validation/suite/rust-drop/tests/spec/field-moves/shared-cleanups/variant-plans.rs)
can occur at several cleanup sites. Sites can share actions when their
field offsets, recipes, flags and branch destinations agree. Each site
uses its own value and tests its own discriminant before dropping fields.
After [inspecting an enum](../../validation/suite/rust-drop/tests/spec/field-moves/shared-cleanups/borrowed-variant-plans.rs)
through a shared reference, each arm can still use the variant it matched.
Keep tracking the discriminant if the path crosses interior mutability or
a mutable or raw borrow could replace the variant. Drop the fields of
the variant present at scope exit exactly once.
A body with many conditional drops and another with many distinct partial
drops must also fit when checked in sequence. Reuse buffers where possible
and reclaim unused capacity when those bodies peak in different tables
([successive bodies](../../validation/suite/rust-drop/tests/spec/field-moves/shared-cleanups/successive-bodies.rs)).

## Run the tests

Run the rust-drop test target from the repository root.

```sh
make validation FEATURES=rust-drop
```

[The manifest](../../validation/suite/rust-drop/tests/manifest.json) covers destructor identity and headers,
field moves, loans, replacement, temporary scope, constant expressions,
and cleanup order. The `order/` fixtures use a no-op `trace(u8)` function so
you can inspect the LowIR call order. For additional executable checks,
write a destructor that records a counter or an ordered sequence and use
the [rust-procedural-lowering backend procedure](../rust-procedural-lowering/README.md#run-the-tests-and-an-executable).

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
