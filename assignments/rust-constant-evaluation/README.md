# Constant evaluation

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-constant-evaluation/tests/) · [534 cases](../../validation/suite/rust-constant-evaluation/tests/manifest.json)

Build on rust-generics's generic bodies, rust-trait-solving's associated items, and
[rust-closures](../rust-closures/README.md) to evaluate the course's const-function subset.
Use Rust 1.101.0, edition 2024, on Linux x86-64 with checked arithmetic and
aborting panics.

## Assignment scope

Implement the typed constant machine exercised by
[the rust-constant-evaluation manifest](../../validation/suite/rust-constant-evaluation/tests/manifest.json). It covers const-function eligibility,
evaluating checked constant bodies, and inspecting the resulting values.

- Check every const body, including unused ones. Reject calls that are invalid
  in const contexts, including when a branch would skip them. Code that
  [control never reaches](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-unreached-calls/main.rs),
  such as a statement after `loop {}`, is not checked for this. Support
  direct const calls, selected inherent calls, eligible constructors and
  recursion with determined arguments. Support ordinary runtime calls to
  const functions through the existing lowering pipeline.
  Evaluate the arguments in caller order before introducing any
  [parameter bindings](../../validation/suite/rust-constant-evaluation/tests/spec/const-machine/native/parameter-patterns.rs).
  Apply each checked irrefutable pattern in the callee, including nested
  fields, ignored values and `ref` bindings. A borrowed field must have
  storage for the duration of that call. Recursive calls need separate
  bindings and storage.
  Moving a whole parameter to the caller transfers its cleanup.
  Moving [one field](../../validation/suite/rust-constant-evaluation/tests/spec/const-machine/destruction/pattern-transfer.rs)
  still leaves a drop check on the parameter, even when that field was
  the only one. Check a generic declaration for every permitted type.
  A [`Copy` bound](../../validation/suite/rust-constant-evaluation/tests/spec/const-machine/destruction/pattern-copy.rs)
  can establish that the field needs no destructor.
  It does so for a [temporary of a constant](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-copy-bounds-in-constants/main.rs)
  as well: with `T: Copy`, `match T::ROOT { .. }` of an `Option<T>` destroys
  nothing. The bound may be that of an associated type, and the value a struct
  with a field of that type.
  For a generic aggregate, look at what its fields hold: `PhantomData<T>`,
  pointers and `[T; 0]` [need none](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-const-parameters-without-drop/main.rs)
  whatever `T` is, at any depth of nesting, while a field that
  [holds a `U`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-const-parameter-may-drop-reject/main.rs)
  needs one for some instance.
  Normalize a field that is [an associated type](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-associated-fields-without-drop/main.rs)
  under the arguments of the value first. An `AtomicPtr<T>` holds such a type,
  which is a pointer for every `T`.
  In a const or static initializer, a call can borrow an array constructed
  by const functions for `'static`. Validate and evaluate the promoted
  array, preserving the entries and backing storage. An ordinary const
  function call in a runtime expression has no such permission
  ([table](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-call-borrows/table.rs),
  [runtime control](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-call-borrows/runtime.rs)).
  Such an array can also hold
  [another static's value](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-static-value-promotion/main.rs),
  but only in a static's initializer. A
  [foreign static's address](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-foreign-static-borrows/main.rs)
  is never part of a promoted value.
  A [constant whose value can hold a cell](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-generic-cell-promotion/main.rs)
  is not promoted. Ask this of a type with parameters as well: a `T` or a
  `Cell<*const T>` that is part of the value counts, a `*const T` or a
  `PhantomData<Cell<T>>` does not.
  A [`ref` binding](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-promoted-bindings/main.rs)
  borrows what its pattern matches. Promote a constant there under the same
  rules, or `let ref last = 2; last` returns a pointer into the frame that the
  function leaves. The rules are the same in a `match`, an `if let` and a
  `while let`. A value that needs dropping is never promoted, or its destructor
  does not run: `match Guard(1) { ref guard => .. }` drops the guard after the
  `match`.
  Arithmetic that overflows is still promoted. The code around it makes the
  check, so the promoted value wraps, and [the amount of a shift](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-promoted-shifts/main.rs)
  is taken modulo the width.
  A [borrowed `const` block](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-const-block-promotion/main.rs)
  is a borrowed constant under the same rules: `&const { f() }` is `'static`
  in a function too, whatever computes the value.
- A binding [under a `&mut` or with `ref mut`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-mutable-patterns-in-lengths/main.rs)
  points into the storage of the matched value. Carry that storage down the
  pattern with the value, so that `*left -= 1` changes the caller's `counter`.
  The rest of a slice pattern names some elements of the same array. The
  evaluation of an array length needs this as much as that of a constant.
- Execute typed statements, loops, scalar operations, assignments, array
  construction, and the supported local borrows. Evaluate only the selected
  branches and short-circuit operands. A reached overflow, divide-by-zero
  operation, invalid access, or forbidden escape is an error. Check the
  declaration and referent permissions before using a borrow.
- A named constant in a pattern that constant evaluation tests compares
  with the constant's value field by field through structs, enums, tuples,
  arrays and references, as the runtime match does. Evaluate the constant
  before testing it. Comparing `str` text needs a const `PartialEq`, so such
  a pattern cannot contain a `str` value. Normalize each field's type first:
  the storage of a [`NonZero<T>`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-nonzero-constant-patterns/main.rs)
  is an associated type of `T`.
- Evaluate closed required initializers and repeat counts. Preserve typed
  identity across selected calls and initializer dependencies. Diagnose
  dependency cycles. Defer undemanded generic and associated initializers
  that need additional arguments. An instance evaluates every constant its
  reachable code mentions, also one of
  [zero size](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-zero-sized-assertions/main.rs)
  whose value is discarded: `const CHECK: () = assert!(..)` is how a generic
  type states [what its arguments must satisfy](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-zero-sized-assertion-reject/main.rs).
- Reject a constant that would be a value of [a type without values](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-uninhabited-values/main.rs),
  however it is made: `transmute::<(), Void>(())` ends the evaluation. A
  constant of type `Option<Void>` or `[Void; 0]` has a value, and so has one
  whose evaluation avoids the call. No static may have such a type, not even a
  foreign one (`uninhabited_static`, an error by default).
- Preserve ownership and cleanup obligations. A const function can transfer
  an owned result to its caller. A value that needs runtime destruction
  cannot be discarded during constant evaluation. Check the source rule
  even for a zero-length repeat that evaluates an operand.
  For a named constant, look at its value and not at its type:
  [`Cell { text, ..Self::EMPTY }`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-updates-from-inherent-constants/main.rs)
  discards the `text` of `EMPTY`, which is fine if that is `None`. This holds for
  free constants and for those of inherent impls. A trait's constant can have
  another value in each impl, so its type decides.
  A const call may borrow a [temporary enum variant](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-call-borrows/borrowed-drop.rs)
  whose fields need no destruction, including one nested in a tuple.
  Check the constructed fields and the enum's own destructor. A function
  call returning the enum still has to account for all variants.
  Apply the same rule to the scrutinee of a constant match. Follow
  [named constants](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-call-borrows/match-drop-named.rs)
  as well as direct constructors. The proof that no cleanup runs does
  not extend the temporary's lifetime.
  Constant evaluation stops at a panic. Native unwind edges in const
  functions retain their runtime ownership and loan proofs.
- Preserve exact scalar bits and the active fields of aggregate values,
  including the supported typed const parameters. Keep repeated elements
  as one value and a count. A pointer to an allocation retains its storage
  identity and access provenance.
- A body can read a const parameter whose value is
  [a struct, an enum, a tuple or an array](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-aggregate-parameters/main.rs).
  Treat each such value as a constant of its own: reads copy it, and
  `&PARAMETER` is the address of read-only data. Two values are
  [two types](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-aggregate-parameters-differ-reject/main.rs)
  and select two bodies, also where only a nested field differs.
- Bound evaluation frames, executed steps, and retained storage. Run
  recursion and loops with iterative frame/step bookkeeping. Reject an
  evaluation that exceeds a limit with a diagnostic. Apply the limit on
  expanding repeated elements to each individual array. Count the bytes
  of all retained values toward the storage limit
  ([independent writes](../../validation/suite/rust-constant-evaluation/tests/spec/constant-array-writes/independent.rs)).
  Each constant starts a new count, whatever the crate's earlier ones used.
  A static can hold [a text of some megabytes](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-texts-of-megabytes/main.rs).
  Copy such a text in units of eight bytes: a record for each byte takes many
  times the memory of the text and soon reaches the limit.
  A hosted crate may compute a constant in
  [arrays of several megabytes](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-large-constant-arrays/main.rs):
  leave its storage 64 times the room of a course unit.
  A loop such as `while at < cells.len()` borrows the array at each turn
  ([table](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-borrowed-table-fill/main.rs)).
  Do not keep a copy of it for each borrow.
- Report a [fault in another crate's body](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-faults-in-provider-bodies/main.rs)
  at the innermost call that this crate makes. Where a generic function of
  the other crate needs the constant itself, there is no such call: name the
  file and line that its provider recorded for the failing expression.

[Comparing an address with null](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-null-checks/main.rs)
runs in a constant through `guaranteed_eq`. An address inside its allocation
or at its end is not null, and neither is one that the allocation's
alignment rules out. The evaluation fails when
[neither answer is certain](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-null-check-undetermined/main.rs).
A [C string's length](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-c-string-lengths/main.rs) can
also be the length of an array type.

[The distance of two pointers](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-pointer-distances/main.rs)
into one object follows from their offsets, before the object has an address.
It is an error for pointers into two objects, for a distance that is no whole
number of elements, and for a negative one in `offset_from_unsigned`. A
constant's type can depend on such a number, so both of your evaluators need
it. A reference to a type without bytes may be any aligned address but null,
and reading through it reads nothing.

[A pointer to an element](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-element-pointers-in-lengths/main.rs)
keeps its whole array as the storage and an offset in it: `add` moves the
offset inside the array or to its end, and nowhere else. A store through the
pointer must be seen by every other pointer to the array, so a subslice such
as a half of `split_at_mut` names the same elements and copies none. `copy`
reads all its elements before it stores the first, as its ranges may overlap.
Those of `copy_nonoverlapping` may not. An access as another type goes
through the bytes, at an address that is aligned for that type. A pointer to
an array of `u8` may not read a `u32`, whatever the address turns out to be.
A cast to a transparent wrapper of the element, such as `*const Letter` for
`struct Letter(u8)`, stays a pointer into the array and can make a slice.
A slice or string made of a part of the array has the length of that part,
not of the storage.
A [cast of the whole slice](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-slices-of-another-element/main.rs),
as `CStr::to_bytes` makes of a `*const [i8]`, keeps the length as well. When
such a constant is a pattern, decode as many elements of the new type from
the storage as the pointer says; a slice type has no size to go by.

A cast of an enum, `three_way_compare` and a transmute all need the enum's
discriminants. Those of
[another crate's enum](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-imported-discriminants/main.rs)
are the numbers in that crate's metadata: `Ordering::Less` is -1, not the
position 0 of its variant.
[An array length](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-enum-casts-in-lengths/main.rs)
can need them before you have read the enum, which may stand further down. Read
its variants first. An impl of `Drop` for it forbids the cast and can come later
still, so check that once all impls are known.

A constant can [unsize a struct around a pointer](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-unsized-pointer-structs/main.rs),
such as a `NonNull<[T; 2]>` that becomes a `NonNull<[T]>`. Rebuild it field
by field at the target's offsets, and give the pointer its length or vtable.

[An element of a raw slice](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-raw-slice-elements/main.rs)
is found from the start of the slice, and its length promises nothing: a raw
pointer may claim `usize::MAX` elements. The start and the element must lie in
the same object, unless they are the same address. Compute the offset without
wrapping. One that does not fit in an `isize` is an error.

[An array length can use a `&mut` again](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-used-mutable-references/main.rs)
after a store through it, a reborrow or a call. Only a use of the reference as
a value of its own moves it out of its variable.

A constant may view one value as a slice: `slice::from_raw_parts(&raw const x, 1)`
of [a local, a field or an array's elements](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-slices-of-locals/main.rs).
Unless a cast changed the pointee, the storage has the type that the pointer names.
Bytes that were never written are an error when the slice reads them.

A constant's body may name types with [lengths to evaluate](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-lengths-within-read-constants/main.rs),
as in `Shared::<[u8; TEXT.len()]>::COUNTED`. Each length is a constant of its own.
Check that it calls only `const fn`s where you type it, and leave it out when you
check the calls of the body around it.

[A length or discriminant](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-lengths-the-machine-knows/main.rs)
may use whatever a constant item may, such as `(a, b) = (b, a + b)` or
`Location::caller()`. Do not write each operation twice for this. The
evaluator that runs while the crate is typed can stop at one it does not know
and leave the value to the machine of the items. First find what the value can
depend on: the bodies it calls, the fields of the types they name, and the
members of the impls they can select. Check these early, then lower and run
them alone. To select an impl you need the headers of all of them, and
[a length in a header](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-lengths-across-files/shapes.rs)
can call any function of the crate. Leave out what the value does not depend on,
but only once the headers are done. [A header may wait for the value](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-lengths-that-headers-wait-for/main.rs)
that you evaluate, like `From<Digits<<Small as Curve>::Size>>`. Its impl is no
candidate for what this value selects. Ask for the header again afterwards. A
dependency that needs this very value is a cycle.
For an inherent member such as `Limb::BITS`, only the impls of `Limb` count. Follow
[the alias in `impl U128`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-lengths-in-aliased-impls/main.rs)
to the struct that it names, and leave the arguments unread: with
`type U128 = Uint<{ 128 / Limb::BITS }>`, they need the value.
The code of another crate may also name the constants of your impls of its traits.
Add these last, and [pass over one that can't be known yet](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-constants-other-crates-may-name/main.rs).
It is often the constant that the length is a part of, as in
`const DOC: &str = { const LEN: usize = total(..); .. }`. If the machine does
come to such a constant, report the cycle there. A fault of the
machine is the program's; only what the machine does not know either leaves the
first error. An expression that names a parameter of the function around it has
no value, so it never goes there.

The typed walk may copy a value where it is borrowed, since safe code cannot
tell. [Unsafe code can](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-pointers-trusted-in-lengths/main.rs):
a raw pointer may be read after its referent's scope or at an address that is
not aligned, and a copy hides both. Note when an evaluation reaches code that
dereferences a raw pointer, calls an unsafe function that takes or returns a
pointer, or uses a union that holds one. The machine, which has allocations
and lifetimes, then confirms the value. The same goes for the unsafe code of
[another crate](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-imported-pointers-in-lengths/main.rs).

A [temporary's storage](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-ended-temporaries/main.rs)
ends in a constant where it ends in a run: with its statement, its block's
tail (since edition 2024) or its branch. So `Cell::new(42).as_ptr()` is no
constant: its value points to nothing. Two kinds of temporaries stay. A
promoted one is a constant of its own, as is a constant function's call that a
constant borrows with `&`. An extended one, in `static mut X: &mut [u8] =
&mut [1, 2]`, belongs to the value. An instance of a generic function ends the
storage where the function's own body lists it.

A [type can be too big](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-objects-too-big/main.rs)
for any object: 2^61 bytes on a 64-bit target, 2^31 on a 32-bit one. A pointer
to such a type is fine. The error comes from what needs the layout, such as a
value, `size_of`, a step of a pointer, or an empty array of such elements.
Compute sizes with arithmetic that saturates, or the size of a huge type wraps
to a small one. A constant fails only when it evaluates such an operation, a
function when it is compiled. The bound is the target's in a length too. An
object of 2^46 bytes or more may exist in a run, but [not in the evaluator's
memory](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-constants-without-memory/main.rs).

An [enum with a `repr`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-enum-tags/main.rs)
keeps its tag, even when it has one variant. The tag is one of the value's
bytes, so `E::A` can be transmuted to a `u8`. In the other direction, bytes
that are no variant's tag are an error, in the finished value and at each cast
or match that reads the tag. A wildcard arm stands for the remaining variants,
not for other tags. The tag of a variant with an uninhabited field is an error
too.

[Each pointer in a constant's value](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-invalid-pointers/main.rs)
is checked with its metadata. A slice must not be bigger than any object. Check
that before its end, on a 32-bit target as well. A
vtable must belong to the trait that the type names, also when the pointer is
raw, is upcast or is asked for the size of its referent; auto traits do not
count. A `Box` is checked as a mutable reference. What either points to must
be the memory of a mutable static, unless it has no bytes. A `NonNull` or the
payload of a niche must not be null, and an address past the end of an object
may be: only an offset that the object's alignment does not divide rules that
out.

[A transmute may make a number that is none](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-unusable-scalars/main.rs),
from a pointer or from uninitialized bytes, and store it in a variable. The
error comes when the number is copied, passed, compared or computed with. A
`bool` or `char` with other bits may even be copied. Do not test each operand
of each operation for this. Note that a transmute made such a value, and check
operands only from then on.

Two pointers that differ have a distance only when
[all bytes between them](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-pointers-in-objects/main.rs)
are in one live object. A step of a pointer stays in its object, and one from
an address without provenance has 0 bytes.
[An element taken unchecked](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-unchecked-elements/main.rs)
must be in its slice, and a call that aborts the program is an error.

[A function, a vtable and a type's identity](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-pointers-to-no-data/main.rs)
have an address in a constant, and 0 bytes there. A reference to `()` may
point to them, a read may not. The words of a `TypeId` are such addresses, so
that no constant depends on the hash, and they become its numbers in the
program's data. [Comparing two](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-type-ids/main.rs)
asks which type all the words name.

A pointer to a function in a constant can need a function of your own making.
An [object's method](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-constants-that-name-methods/main.rs)
such as `Shape::area` as `fn(&(dyn Shape + 'static)) -> u32` looks up the vtable
of its argument. A function with
[`#[track_caller]`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-tracked-functions-in-constants/main.rs)
takes one argument more than the pointer's type says, its caller's location.
With its own address in the constant, it would read whatever the register has.

[References in a `ManuallyDrop`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-dangling-in-manually-drop/main.rs)
may dangle, since what they refer to may be freed first. They are not followed,
but null, an unaligned address and metadata of no type are errors there too.

[The pieces of a pointer](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-pointers-in-pieces/main.rs)
that a value brings together again, all of them and in their order, are the
pointer. This holds for the fields of a struct as for bytes that are copied.

[A constant without bytes](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-addresses-without-data/main.rs)
needs no storage: the address of a promoted one is its alignment, in a function
as in another constant's data. A static has storage whatever its size.

An initializer can name [statics that come after it](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-tables-of-later-statics/main.rs),
a table of them thousands. If the evaluation starts again for each one that has no
value yet, it takes the square of the time, and of the memory if every run leaves
its allocations behind. Evaluate the named statics first. Two that name each other are
no cycle as long as neither reads the other's value.

The metadata of a crate has the value of most constants. One whose type has a destructor is
[evaluated again](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-imported-constant-of-many/main.rs)
in the crate that uses it, and its initializer is not among that crate's sources.

A reference to [a cell in read-only memory](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-cells-in-read-only-memory/main.rs)
is an error, since a write through it is allowed. Only the value tells where
cells are: an `Option<Cell<u8>>` that is `None` has none, and neither has a
`Cell<[u8]>` of length zero.

A constant may refer to another only if that holds no memory that can change.
For a value of a type parameter, [a `Freeze` bound](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-freeze-bounds/main.rs)
tells: its own, one on the trait or impl, or a supertrait's.

[Memory compared by its bytes](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-compared-bytes/main.rs)
must hold numbers: a pointer's bytes, padding and bytes never written have
none. The access is checked before the first byte is, so that two ranges which
differ early are still both in their objects.

[No value has an empty type](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-empty-types-in-constants/main.rs).
A union's field or a pointer may name a place of one, but reading that place
is an error, also when nothing uses the result.

[A body runs only when the constants it names have values](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-required-constants/main.rs),
those on a path that it does not take included. An operation there may go
wrong, but naming a constant whose value is an error is itself one. This also
holds for `const` blocks and for functions called in lengths. Code after a
`return` names nothing, and a function that is named but not called needs
nothing yet.

[A `const` block of a function that nothing calls](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-unused-const-blocks/main.rs)
is evaluated too, so that an assertion in one holds for the whole crate. Two
things excuse it: a type or const parameter in scope, on which its value may
depend, and a path that known conditions rule out.

[A function compiled without overflow checks](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-constants-that-wrap/main.rs)
wraps in a constant too, so that a call has one value in the whole program.
Initializers, lengths and `const` blocks have the checks whatever the options
say, and a division by zero is always an error.

[An `async` block](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-async-in-constants/main.rs)
is not allowed in a constant or a `const fn`, on a path that is not taken
either. Its body, like a closure's, is no part of the constant.

[A repeat count can name a generic `Self`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-lengths-of-generic-self/main.rs).
Its value then must not depend on the parameters: `size_of::<&Self>()` is a
number and `size_of::<Self>()` is an error. Take care that a layout without
its arguments is unknown and not empty, also that of a local whose value takes
no part in the result.

An impl may give [a trait's constant for such a `Self`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-trait-constants-of-generic-self/main.rs),
which then replaces the trait's default. The count is checked under the bounds
of its function, but what a bound only promises has no value yet.
[Other anonymous constants](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-generic-self-in-lengths/main.rs)
may not name a generic `Self` at all: the lengths of array types, const
arguments and discriminants. Generic means over the impl's parameters, its
lifetimes included. [`impl Text<'static>` and `impl Stored for fn(&u8)`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-concrete-self-in-lengths/main.rs)
have none, so `[u8; Self::SIZE]` is allowed there.

[A length can name its own type](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-lengths-of-own-type/main.rs):
`links: [u8; size_of::<&Node>()]` in `Node` needs no layout of `Node`, and
neither does an associated constant of it. `size_of::<Node>()` there is a
cycle, also through a constant, a function or another type's length. While the
fields of a type are being elaborated its layout is unknown. Do not lay it out
with the fields found so far.

The [width of a pointer](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-pointer-widths-in-lengths/main.rs)
still needs one field. `*const Bytes` is wide if the last field of `Bytes` is
unsized, which may be known only under its arguments: `&Outer<u8>` is thin and
`&Outer<str>` is wide. Lower the type of that field alone. The other fields may
ask for the very length that you evaluate. Never take a field that is not known
yet for a sized one, or the length is wrong without an error.

[An impl's header can need a member of its own type](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-members-in-impl-headers/main.rs):
`impl Uint<{ U256::LIMBS / 2 }>` stands beside the generic impl that has
`LIMBS`. Elaborate only the headers of the impls that have a member of the
name looked for, which their items tell. With all headers of the type, this
one would be needed for its own argument. That remains a cycle if no other
impl has the member. A function that such a header calls may have no signature
yet: elaborate it on demand.

The value of `needs_drop::<T>()` depends on impls that no path names. A
[length in a struct or a static's type](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-destructors-in-lengths/main.rs)
is evaluated before the impls are checked: find the crate's `Drop` impls when
the first such value asks for them. Without them the answer is `false`, and
the program has a wrong length and no error.

Some intrinsics of core have a body, for compilers that don't know them.
Evaluate the call yourself, as for one without a body. A crate that
[calls `rotate_left` in a `const fn`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-imported-rotations/bits.rs)
doesn't have that body among its instances. A length is typed before the
traits' signatures are known: a trait method that it calls
[is an error](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-trait-call-in-length-reject/main.rs),
as a trait's methods are not `const`. With the unstable feature `const_trait_impl`
a trait can have such methods: elaborate the signature that a
[call in a field's type](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-const-traits-in-lengths/main.rs)
names and make the trait's impls ready, then select the method as usual. A
signature that needs its own method for a length is a cycle.
A parameter's type can be
[what an impl says](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-projected-signatures-in-lengths/main.rs).
For `read(Volt(2))` with `const fn read(unit: <Meter as Port>::Unit)`, make that
impl ready first. The signature belongs to the function item's type: look for
projections there too, and not only in the types that the body writes.

[`mem::variant_count`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-variant-count/main.rs)
counts the variants that an enum declares, so `Option<!>` has two. The type
has to be known: in a function with a type parameter, wait for the instance.

A host has no `f16` or `f128`. Their
[rounding, remainder and fused sum](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-wide-float-methods-const/main.rs)
work on the significand and exponent and round once: `1.001 * 1.001 - 1.002`
is zero in `f16`, but `mul_add` keeps the bits that the product would lose. A
constant is also stricter than a run. Of `-0.0` and `0.0`, `max` gives the
left one, for every float type, although the body that core writes for it
gives the right one.

An integer [becomes a float with one rounding](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-conversions-round-once/main.rs)
too, in a constant and in a value that only the optimizer knows. `2^63 + 2^39 + 1`
lies just above the middle of two `f32` and goes up. By way of an `f64` it would
lose the last bit first, and then go to the even neighbor below. A `long double`
of x86 has room for every `u64`, but not on every thread: Windows starts one with
the x87 unit rounding to 53 bits. On an Arm Mac it is an `f64`. Convert to the type
asked for right away.

`const_allocate` is such an intrinsic: its body returns null, for the running
program, and the evaluator returns
[new uninitialized memory](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-allocations-of-constants/main.rs).
`const_deallocate` ends it and needs the size and alignment it was made with.
After `const_make_global` nothing may write to it. A constant's value must not
reach memory that is neither, as it must not reach a local.

The [rust-constant-evaluation manifest](../../validation/suite/rust-constant-evaluation/tests/manifest.json) also covers constant memory, symbolic
allocation graphs, slice and unsized constant values, and const callables
(including closures and method/associated calls). rust-frontend-acceptance
exercises these rules together with editions, macros, unwinding, async, and
cross-crate artifacts.

Separate checking a body from evaluating a particular call. Start with the
[ordinary cast from rust-unsized-types](../../validation/suite/rust-unsized-types/tests/spec/casts/reference-unsizing/const-generic.rs),
then use the [constant caller](../../validation/suite/rust-constant-evaluation/tests/spec/const-casts/array.rs). The
resulting slice must retain its length and valid storage. For an
[inline constant containing a closure](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-owners/inline-closure.rs),
identify which initializer owns the value before following the eventual
function-pointer call.

In the [selected scalar pattern](../../validation/suite/rust-constant-evaluation/tests/spec/projected-initializer-patterns/selected-scalar.rs),
resolve `Tag`'s associated type to `u8` and evaluate the initializer through
`T::V`. The program matches `*x` against the resulting constant and checks
both a match and a mismatch at runtime.

Remove configured-out fields and their initializers before checking
[static](../../validation/suite/rust-constant-evaluation/tests/spec/inline/static-cfg-valid.rs) and
[constant](../../validation/suite/rust-constant-evaluation/tests/spec/inline/const-cfg-valid.rs) expressions. The
[same expression when enabled](../../validation/suite/rust-constant-evaluation/tests/spec/inline/static-cfg-reject.rs)
must satisfy constant-call rules. For destruction in an inline constant,
check the value actually initialized. An [empty variant](../../validation/suite/rust-constant-evaluation/tests/spec/inline/empty-inline.rs)
holds no payload to drop.

Do not evaluate an inline constant that [control cannot reach](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-unreached-constants/main.rs):
in rustc it is gone with the block around it. Control has left if an earlier
statement returns, but also if the condition, the scrutinee, the iterator or the
guard before it does. The body of `if false` can be reached as far as anyone
looks here, so its constants are evaluated.

## Command-line interface

```text
rustgm --emit-constants [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
rustgm --emit-lowir [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
```

Use rust-procedural-lowering's input and output options. `--emit-constants` checks a crate and
reports its completed value graph. It accepts a source file without `main`.
Use `--emit-lowir` for executable cases. A source error exits 1 with a
diagnostic and empty standard output.

## Constant inspection format

Begin with `constants 1`. Emit declarations, roots, typed value rows, and
allocation rows, then close with the summary.

```text
declaration def=D kind=function type=T const=BOOL status=STATUS
declaration def=D kind=KIND type=T const=true status=STATUS
declaration source=FILE:NODE kind=inline type=T const=true status=STATUS parent=FILE:NODE
root initializer def=D type=T value=vV storage=none|aA
root associated-instance instance=D:ARGS type=T value=vV
root inline source=FILE:NODE type=T value=vV
root promotion owner=OWNER instance=none|T expression=E type=T value=vV
value vV type=T PAYLOAD metadata=METADATA
allocation aA type=T STORAGE
eof declarations=N roots=N values=N allocations=N
```

Order named declarations by definition ID and inline declarations by source
identity. List closed initializers first, then completed associated values,
inline values, and proved promotions. A deferred declaration has no value root
until evaluation completes. Number values and allocations separately from
zero in breadth-first discovery order. Seed the graph with the roots in order,
visit product fields in stored order, and share backing allocations by identity.
Hexadecimal payloads use lowercase digits and the width given by the fixture.

The [entry-free example](../../validation/suite/rust-constant-evaluation/tests/spec/inspection/library.rs) computes a scalar
constant and takes two shared references to the same static. Its
[expected output](../../validation/suite/rust-constant-evaluation/tests/spec/inspection/library.rs.ref) shows four initializer
roots and a single backing allocation. The complete value and allocation
spellings for other forms appear in the corresponding fixture outputs.

## Run the tests

Compare a nonzero inline constant used directly with the same value
read through a promoted reference. Check the bytes in a running program.
If only the second read produces zero, trace the initializer into the
promoted allocation and through emission. Repeat across a provider and
a fresh client in [rust-crate-metadata](../rust-crate-metadata/README.md).

Run the rust-constant-evaluation test target from the repository root.

```sh
make validation FEATURES=rust-constant-evaluation
```

The manifest selects the inspection or LowIR mode for each case. Use the
[rust-procedural-lowering backend procedure](../rust-procedural-lowering/README.md#run-the-tests-and-an-executable)
for executable cases.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
