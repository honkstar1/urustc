# Async ownership

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-async-ownership/tests/) · [12 cases](../../validation/suite/rust-async-ownership/tests/manifest.json)

> This lesson also runs programs over the original standard library. [Set up its sources](../rustgm.md#original-sources) first.

The course suite checks pointer receivers. The hosted and separate-crate
suites check actual polling, retained storage and destruction.

Extend [rust-async-lowering](../rust-async-lowering/README.md)'s suspension state machines with borrowed
storage, pinning, cancellation, and async destruction. Reuse the ownership
and loan checks from rust-moves–rust-drop and the applicable pointer validity rules
from rust-unsafe-semantics.

## Ownership across suspension

Prove the lifetime and place of each retained borrow. Preserve captured
storage at the required address when the future is pinned. Check reborrows,
receiver selection, `Unpin` requirements, and projection legality. Keep
storage and cleanup obligations valid at each suspension, resumption, and
exit. Include self-referential state, async closures, and async trait
methods. An async closure's body result is not its call's returned future.
That body is [no coercion site](../../validation/suite/rust-async-ownership/tests/spec/hosted-async-closure-results/main.rs)
either, unlike the body of an `async fn`. The future's output has the body's own
type, so `async || -> Box<dyn Fn()> { Box::new(|| ()) }` is an error.
The captures of the two differ as well: the future may take by value what the
closure borrows. Keep a record for each, also where
[several threads check the bodies](../../validation/suite/rust-async-ownership/tests/spec/hosted-many-async-closures/main.rs)
of a large crate and hand their results over.
For a lending call, retain the receiver borrow until the returned future is
finished or dropped. A consuming call owns its captured environment instead.
A call whose body uses captures only
[through shared references](../../validation/suite/rust-async-ownership/tests/spec/hosted-futures-of-shared-captures/main.rs)
copies these references. Its future borrows nothing of the closure and may
outlive it.
The future [holds no value of its output type](../../validation/suite/rust-async-ownership/tests/spec/hosted-futures-hold-no-results/main.rs).
For `Future + 'static`, ask the captures and the arguments alone: an output of
type `Option<&'a T>` or a captured function whose result names a shorter
lifetime is no obstacle.

The body of an async function or closure moves
[each argument to a variable of its own](../../validation/suite/rust-async-ownership/tests/spec/hosted-parameters-of-async-bodies/main.rs),
whose lifetimes the argument's outlive. So `mut request: Request<'_>` can be
given a borrow of a local there. In a plain function a parameter keeps the
lifetimes of the signature, and the same assignment is an error.

Any [function whose result is a future](../../validation/suite/rust-async-ownership/tests/spec/hosted-async-callables/main.rs)
implements the async callable traits too: an `async fn`, a method, a function
of another calling convention or a pointer to one. The call's future is the
function's result, and the trait's `Output` is that future's. Resolve both
in a crate that names no other callable trait.

A closure `|n| twice(n)` returns the future of `async fn twice`. Once all bodies
are checked, its type can be written in two ways: as the opaque result of
`twice` or as the body that it hides.
[`F: Fn(u32) -> R` holds with either](../../validation/suite/rust-async-ownership/tests/spec/hosted-services-from-async-functions/main.rs).
When you prove such a bound at that time, for `R: Send` for example, replace the
opaque types on both sides before you compare.
An `async fn` can implement a method that returns
[`impl Load<Value = impl Reader + 'static>`](../../validation/suite/rust-async-ownership/tests/spec/hosted-values-of-borrowing-futures/main.rs).
Its future borrows the arguments, and the value need not. Resolve `Value`
through the implementation that makes every future a `Load`, which may stand
further down, and ask `'static` of the type it gives. A projection on the
future would hold everything that the future borrows.

An [async block](../../validation/suite/rust-async-ownership/tests/spec/hosted-block-poll/main.rs) can borrow a local
through several polls, mutate one field while the caller uses a sibling,
or take ownership of a value that it consumes. Choose the capture for each
place and carry every borrowed lifetime in the future. Reject conflicting
access while the future can still use a borrow. Dropping a pending future
releases the borrow and leaves the caller's value in its last written state.
A function that [stores the future](../../validation/suite/rust-async-ownership/tests/spec/hosted-spawned-futures-outlive/main.rs),
like `fn spawn<F: Future + 'static>(task: F) -> Handle<F::Output>`, asks
`'static` of every borrow that the block holds.

The type of [what a future gives](../../validation/suite/rust-async-ownership/tests/spec/hosted-lifetimes-of-what-futures-give/main.rs)
has lifetimes of its own, which an expression like `(Word { text }, rest)` does
not write. Number them all, in the order of the type, before you relate the
future's `Output` to its body. If you forget one, the next lifetime takes its
number: a valid program is then rejected, and `Output` may promise a longer
borrow than the body returned.

## Cancellation and destruction

Pair the [rust-async-lowering loop](../../validation/suite/rust-async-lowering/tests/spec/hosted-pending-drop/main.rs)
with a future that owns a guard across `Pending`. Record the trace before
dropping the future and again afterward. Only the second example has
a live guard to destroy on cancellation. Compare with unwinding from a
poll after resumption and check that each guard is dropped once.

A call [`f(x.await)`](../../validation/suite/rust-async-ownership/tests/spec/hosted-boxed-callees-across-suspensions/main.rs)
with `f: Box<dyn FnOnce(u32)>` has already taken `f` when it suspends. Save the
object's pointer and table in the future, and destroy the object if the future
is dropped there.

Use the actual source `AsyncDrop` declarations and checked Pin receiver.
Implement the compiler-generated operation for `async_drop_in_place`.
Retain its suspension and cleanup behavior, including recursive cleanup
of owned fields. Source placeholders and declaration metadata alone
supply no generated state machine. Polling the helper is what runs async
cleanup. Dropping the helper does not poll it or run the rest of its async
destruction. If an async destructor unwinds, run the ordinary synchronous
cleanup for the remaining fields in declaration order. Do not repeat a
completed field or re-enter the failed destructor through its sync counterpart.

Destroy only the initialized values owned by the suspended or completed
state. Preserve source cleanup order and the exclusion between Copy and
destruction. Use [rust-crate-metadata](../rust-crate-metadata/README.md)'s typed artifact boundary for
imported operations and the source and body transport needed to execute
them.

## Tool surface

Use the pinned CPPGM library directly to compile the checked state machines,
poll calls, and cleanup paths. Reuse [rust-procedural-lowering](../rust-procedural-lowering/README.md)'s object output
and [rust-std-bootstrap](../rust-std-bootstrap/README.md)'s whole-graph build path. Keep the existing
LowIR text output for diagnostics and execution by the student grader. Do not use a
LowIR text round trip as your compiler's normal object-generation path.

Check `Send` and `Sync` against the initial captures and the values live
at each suspension. A [scoped reference counter](../../validation/suite/rust-async-ownership/tests/spec/hosted-future-send-scoped/main.rs)
dies before the await. [Keeping it across the await](../../validation/suite/rust-async-ownership/tests/spec/hosted-future-send-held/main.rs)
prevents the future from implementing `Send`. In a
[bound lending call](../../validation/suite/rust-async-ownership/tests/spec/hosted-lending-capture-input/main.rs)
the saved receiver precedes the written arguments. A first poll must
recover both the captured total and the increment.

The condition of an `if`, a `while` or a match guard
[ends the temporaries that it created](../../validation/suite/rust-async-ownership/tests/spec/hosted-borrows-that-end-with-conditions/main.rs)
before anything else runs, also those that only borrow. In
`while rows.next().await.is_some() { pause().await; }` the future holds no row
while the body is suspended. A `while let` holds its row to the end of the body.

A future may hold [a value of a struct with lifetimes](../../validation/suite/rust-async-ownership/tests/spec/hosted-literals-held-in-futures/main.rs)
across an await. `unsafe impl Send for Request<'_> {}` and
`for<'a> <M as Service<Request<'a>>>::Call: Send` answer for the held
`Request { bytes: &bytes, .. }` too, although its lifetime is known only to the
region check.

The same holds for [the result of a future](../../validation/suite/rust-async-ownership/tests/spec/hosted-results-of-borrowing-tasks/main.rs).
If its body ends in `Page { title, first, rest }`, compare this type with the
`Page<'a, S::Cursor>` of a bound without their lifetimes. Then let the region
check relate the lifetimes: a result that borrows from a local is an error.

No one outside the future can name the lifetimes of [what it holds across an
await](../../validation/suite/rust-async-ownership/tests/spec/hosted-lifetimes-held-in-futures/main.rs).
Prove `Send` for such a value with each of them a placeholder of its own. `unsafe
impl Send for Pinned<'static> {}` then does not apply to a held `Pinned<'_>`,
and `impl<'a, T: Send + 'a> Send for Slot<'a, T>` needs a `T: 'static`. The
captures are different: they keep the lifetimes of the caller's borrows, so a
future that only captures a `Pinned<'static>` is `Send`.

Async functions can [await each other](../../validation/suite/rust-async-ownership/tests/spec/hosted-futures-that-await-each-other/main.rs)
through `Box::pin`. The proof for one future then meets the others again and
again. Remember what a future requires of lifetimes together with the proof that
it is `Send`, and do not prove it again: the number of ways through nine such
functions is almost a million.

A future holds the futures that it awaits. An `async fn` that awaits a call of
itself would hold a value of its own type and have no size.
[Report this at the function](../../validation/suite/rust-async-ownership/tests/spec/hosted-futures-within-themselves/main.rs)
whether or not the program calls it: look for a generated body among the types
that its own frame saves, through fields, captures, hidden types and other
futures. A pointer such as the one in `Box::pin` ends the search. So does a
type parameter, whose layout is not known until the function has arguments.

## Check your implementation

Cancel at each suspension state and observe the actual cleanup order.
Test completion, self-reference validity, moved captures, and recursive
async destruction. Include a separate consumer of an imported async
operation. Run native controls to check the selected constructor,
polling, and cleanup behavior.

Run the hosted programs alone with
`make -C validation/suite/rust-async-ownership test-hosted`, and the separate
[provider and consumer](../../validation/suite/rust-async-ownership/tests/spec/source-borrowed-transport/)
with `CASE=tests/spec/source-borrowed-transport`. Each manifest declares the
output.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
