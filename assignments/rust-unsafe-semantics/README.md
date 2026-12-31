# Unsafe language

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-unsafe-semantics/tests/) · [445 cases](../../validation/suite/rust-unsafe-semantics/tests/manifest.json)

Extend the ownership checks from [rust-moves](../rust-moves/README.md), loan checks
from [rust-borrow-checking](../rust-borrow-checking/README.md), and closure captures from
[rust-closures](../rust-closures/README.md) with unsafe operations. Use Rust 1.101.0, edition
2024, on Linux x86-64 with checked arithmetic and aborting panics.

[The rust-unsafe-semantics manifest](../../validation/suite/rust-unsafe-semantics/tests/manifest.json) covers unsafe permissions, raw and
packed places, static storage, and runtime unions. rust-frontend-acceptance carries the broader
constant pointer and byte provenance, interior mutation, and wide-value
validity requirements.

## Unsafe contexts and diagnostics

- Track unsafe contexts lexically while checking typed bodies. An unsafe block
  supplies permission to descendant expressions and closures. A nested item
  starts its own context. A call to an unsafe function requires permission,
  including selected methods and calls through function pointers.
  Infer an [array of safe and unsafe pointers](../../validation/suite/rust-unsafe-semantics/tests/spec/callable-safety/array-join.rs)
  with a common unsafe function pointer type, even when the safe pointer comes first.
- Apply the edition's `unsafe_op_in_unsafe_fn` policy to operations in unsafe
  functions. Lexical lint levels for this policy and `static_mut_refs` can
  reach nested items independently of unsafe permission. An explicit unsafe
  block satisfies the unsafe-operation lint. Descendant `allow` or `warn`
  cannot weaken `forbid`.
- `unsafe_code`, allowed by default, reports [everything written `unsafe`](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-unsafe-code/main.rs):
  blocks, functions, traits, their impls and external blocks, and also `global_asm!`
  and the attributes that promise something, such as `#[no_mangle]`. These
  attributes belong in `#[unsafe(..)]`. Most may stand without it before
  edition 2024, which is `unsafe_attr_outside_unsafe`. The edition is that of the
  attribute's name, which a macro may have taken from its caller. A lint level
  counts for any node below it, and code that another crate's macro wrote is not
  reported. So [an item of a function's body](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-lint-levels-inside-bodies/main.rs)
  is also under the attributes of the blocks, statements and arms around it.
- Some mistakes with pointers and with library calls [show in one body](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-pointer-and-call-lints/main.rs)
  and are errors by default: a write or a `&mut` through a pointer made from a
  `&T`, a larger type than the reference was made from, a dereferenced or passed
  null pointer, `transmute` of a `&T` to a `&mut T`, `drop` of a
  `ManuallyDrop`, `discriminant` of a type that is no enum and
  `from_utf8_unchecked` of other bytes. `drop` and `forget` of a reference or a
  `Copy` value are warnings. Follow a pointer back through casts, blocks and
  immutable `let`s. Know a library function by its `#[rustc_diagnostic_item]`,
  not by its name. A value that is all `UnsafeCell` may be written, a pointer to a
  part says nothing of the whole, and a type without a size may be read from a
  null pointer. Under `--cap-lints warn` no `forbid` holds.
- An assignment or a mutable borrow through a raw pointer does not end at the
  pointer: [the place that holds it](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-places-to-raw-pointers/main.rs)
  is used mutably too. Each overloaded `*` and index on the way becomes
  `deref_mut` or `index_mut` if the type can do that, which needs a mutable
  binding below it. Where it cannot, the shared call stays, since reading the
  pointer is enough. No `deref_mut` is inserted for a `ManuallyDrop` in a union:
  an assignment there would drop a value that may not exist.
- `dangerous_implicit_autorefs`, an error by default, is about a reference to
  what a raw pointer points to [that the source does not show](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-implicit-references/main.rs).
  Fields and built-in indices only lead to a place. An overloaded index or `*`
  borrows it, and so does a method call's receiver. For methods it counts
  only if the library marks the method with `#[rustc_no_implicit_autorefs]`, so
  keep that mark in its metadata. The receiver that becomes a slice from an
  array is exempt.
- A type that only a diverging expression decides is `!`, and no value of it
  exists. `never_type_fallback_flowing_into_unsafe`, denied by default, reports
  [an unsafe operation that would make one](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-undecided-unsafe-results/main.rs):
  a call whose type arguments or result have such a type, the read of a union's
  field or a dereference. Look for it before the defaults apply.
- The compiler may copy or drop the function around an `asm!`, so
  [a label in its template](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-asm-labels/main.rs)
  is a number. `named_asm_labels` denies any other one, also one that an argument
  may complete. `binary_asm_labels` denies `0`, `1` and longer ones of these
  digits, since `0b` is a number in x86's Intel syntax. Labels begin a statement,
  which ends at a `;` or its line. A `global_asm!` and a naked function without
  type or const parameters are assembled once and may name what they define.
- Emit warnings with their original source or expansion location. Preserve
  warnings even if a later error rejects the program. Report a use only once.
  Where allowed by a lint, continue normal type, move, initialization, loan,
  layout, and constant eligibility checks.

The [raw dereference in an unsafe function](../../validation/suite/rust-unsafe-semantics/tests/spec/contexts/raw-fn-body.rs)
and its [expected diagnostic](../../validation/suite/rust-unsafe-semantics/tests/spec/contexts/raw-fn-body.rs.ref.stderr)
illustrate a passing program with a warning.

## Raw and packed places

Use different typed operations for raw-pointer and reference dereferences.
Check the pointer value before accessing its referent. Unsafe permission is
required for raw loads, stores, and field projections. Enforce pointer
mutability, Copy requirements on by-value reads, and alignment for references.
A plain raw address creates no reference loan or reference alignment promise.
The direct `&raw const *p` and `&raw mut *p` forms can preserve the pointer
without reading its referent.

When a [loop borrows through a raw pointer](../../validation/suite/rust-unsafe-semantics/tests/spec/native/fresh-raw-borrow.rs),
each evaluation produces a new reference. Follow any reborrows through
locals and pattern bindings. A reference saved from an earlier iteration
can remain live while the next iteration borrows another element. It is
the unsafe code's responsibility to choose disjoint elements. If the loop
instead reuses [one safe reference](../../validation/suite/rust-unsafe-semantics/tests/spec/native/repeated-safe-borrow.rs),
ordinary loan conflicts apply across iterations and within each iteration.

With `let entry = unsafe { &*new };` the code chooses how long `entry` lives. A
function may return [`&entry.value` as `&'g V`](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-fields-behind-raw-pointers/main.rs).
That needs `V: 'g`, which the result's type promises, but nothing of `entry.key`.
So borrowing from `*new` does not by itself require that all of `Entry<K, V>`
outlives the reference. Writing the type does: `let entry: &'g Entry<K, V>` needs
`K: 'g`.

A slice or `str` built from a data pointer and a length has that length, even
when the pointer starts a longer allocation. Indexing, patterns and later
reborrows use it, as in the
[raw-parts constants](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-raw-slice-length/main.rs).
For a pointer into an allocation, all bytes of a published reference
must lie inside that allocation. A zero-length view can start one past
the last element.

When [reborrowing the same slice](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-slice-reborrow/main.rs)
through a raw pointer, keep the address and length together. If the reborrow
is the only use of the dereference, copy the two words as a single value
in hosted code. Capture them before any change to the source pointer.
If a later argument redirects that pointer, the earlier argument must
still refer to the original elements with their original length. A
subslice has its own starting address and length. In all cases, the bytes
of the referenced elements stay in place.

In [a table with empty slices](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-empty-slice-storage/main.rs),
an empty slice still has a nonnull data pointer aligned for its element
type. For an anonymous zero-length array, the element alignment itself
can serve as the address. This avoids a separate object and relocation
for each empty field in a large constant table. Decide this from the
backing array. A view of a static field or the end of an existing array
must keep its original address. A slice of five zero-sized elements
still has length five.

When an integer supplies the address, preserve its exact bits through
[shared and mutable reborrows](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-numeric-empty-reborrow/main.rs).
Check the byte extent separately from the element count, as in
[these constant slices](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-numeric-slices/main.rs).
Without an allocation, the extent must be zero. The address must still
be nonnull and aligned. An empty slice of an uninhabited type is valid
because it contains no elements. Even one such element would be invalid.
An [allocation-backed pointer](../../validation/suite/rust-unsafe-semantics/tests/spec/raw-shared-reference/uninhabited.rs)
also cannot form a reference to an uninhabited value, even at size zero.
When a reference to an array becomes a slice, carry the array length
into the metadata word even if each element occupies zero bytes.
Reading the length needs only the metadata word. Keeping that word
and the address gives no permission to read or write backing bytes.

Access to mutable statics requires unsafe permission. Under edition 2024's
default lint settings, forming an explicit or implicit reference to one is
denied. A raw address is a distinct operation. When an assignment overwrites
an initialized mutable static, run the applicable destruction before storing
the replacement.

Where the lint allows a reference to a mutable static, the borrow checker keeps
no loan of the static: rustc reaches it through a raw pointer. Two references
and a store by name may overlap in the source, as in
[access through several references](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-shared-static-access/main.rs).
They name one object, so each sees what the others wrote.

Keep packed by-value operations separate from creating references to packed
fields. Form a reference only where its required alignment is guaranteed.
Capture paths stop before a packed field, at a union, or before a raw-pointer
dereference. Retain the full path for checking the actual access. Writing a
raw pointee can capture the pointer by read. Writing the pointer's own slot
instead requires a mutable capture.

Compare [ordinary indexed assignment](../../validation/suite/rust-language-hooks/tests/spec/index-mut/store-order.rs)
with [the mutable-static trace](../../validation/suite/rust-unsafe-semantics/tests/spec/operators/index-mut/store-order.rs).
Check the order of the right side, index expression and selected method.
For a raw pointer returned through a shared index, distinguish modifying
the [pointee](../../validation/suite/rust-unsafe-semantics/tests/spec/operators/index-mut/raw-deref-shared.rs) from
modifying the indexed slot. Only the latter needs mutable indexing.

[Equal constants](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-equal-constants/main.rs)
can share one object in read-only memory. Every static keeps its own
storage. So does memory that the program can write, such as the array behind
a mutable reference in a static, or the cell that each use of a constant makes.

A [returned record](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-result-places/main.rs) can initialize
a new field directly when its storage has the required alignment. A packed
field can have weaker alignment. An assignment to an existing value must
allow the call to read the old value before replacing it.

A constant such as `MaybeUninit::uninit()` has no initialized byte.
Storing it, or an array of it, writes nothing, and what the place held
before may stay. In
[the buffer on the stack](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-uninitialized-constants/main.rs),
emit no copy and no loop for `[const { MaybeUninit::uninit() }; N]`.
One initialized byte is enough to need the store, as in `u_parts`. The
zeros of `MaybeUninit::zeroed()` are initialized, and so is the tag of
`Some(MaybeUninit::uninit())`.

A scalar can stay in a temporary when each read follows a write in
the same block or uses the same incoming parameter on every path.
Account for every use of its storage first. In
[the byte replacement loop](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-scalar-slots/main.rs),
a helper writes just one byte of a word through a pointer. Preserve
the other bytes and use the updated word on the next iteration.
A loop can run zero times, and either branch can produce the next
value for the loop. In `copies`, take each snapshot at the point
of the copy. A later write through the pointer changes the live record
and leaves both earlier snapshots intact.

## Destination and aliasing

[Constructing a value in its destination](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-direct-objects/main.rs)
can avoid a temporary and a copy. Prove the destination is available
for the whole operation. Evaluate fields in source order and preserve
old values a raw pointer, a destructor or another argument can still
observe. On replacement, finish evaluating the new value before
destroying the old one. Follow both branches of a join and distinguish
a last move from a copy whose source remains live.

In [the copy chain](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-copy-chain/main.rs), pass the
selected row to the next call without copying it through another private
slot. Two consecutive transfers of the same bytes can become one when
the intermediate slot has no other use and the endpoints are disjoint.
Use the weaker alignment. Preserve reads at their evaluation points,
including across pointer writes and calls. The windows in `slide` overlap
in both directions. Each assignment must read the entire old row before
writing the new one.

In [copies between local rows](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-copy-operands/main.rs),
name the two objects as the operands of the copy. A static can be an
operand too. Take a local's address only for a use that needs a
pointer. The copies then say by themselves that no pointer to the row
exists before `&raw mut live`.

The two-byte input to `pair` has only byte alignment. Preserve that
guarantee when shortening a chain. A pointer into the middle of an
array can start at an odd address. You may retain the full sequence
of snapshots for a weakly aligned object, including copies between
private slots after the initial read.

## Unions

Lay out each union field at offset zero. Initialize exactly the selected field
and share the backing storage across field views. Reading or borrowing a field
requires unsafe permission. Assigning a field follows normal assignment rules.
Different fields overlap for loans, while disjoint subfields of one field can
retain their separate places. A move from a non-Copy field consumes the
containing union. Use the canonical `ManuallyDrop` rules for eligible fields,
and run an explicit union destructor without automatically destroying the
overlapping fields.

A constant expression that reads a [union field](../../validation/suite/rust-unsafe-semantics/tests/spec/hosted-union-field-promotion-reject/main.rs)
is not promoted. Its temporary ends with the enclosing statement.

For a projected field, apply the union's declared equalities before
checking whether the field is allowed. [`Item = u8`](../../validation/suite/rust-unsafe-semantics/tests/spec/unions/projected-byte.rs)
allows a byte field. [`Item = Owner`](../../validation/suite/rust-unsafe-semantics/tests/spec/unions/projected-owner.rs)
requires a wrapper such as `ManuallyDrop` when `Owner` lacks `Copy`.

A reference read from a field written with another pointer type keeps the
stored address and metadata and views that storage at its own pointee type,
as a pointer cast does. A pointer to a slice, a `str` or a struct ending in
one stores its data address and its length as separate words. The reference
must be aligned for its pointee and stay inside its allocation for the
pointee's whole size, prefix included; integer words have no allocation for
it to view. The field of a `repr(transparent)` wrapper around an unsized tail
is the viewed storage itself, as in the
[`str` wrapper](../../validation/suite/rust-unsafe-semantics/tests/spec/union-reference-views/str-tail.rs).

When the reference views a struct with a sized prefix, a field of that
prefix uses its byte offset from the data address. The slice tail starts
after the prefix and its padding. Keep the pointer's element count for
the tail, including when that count is zero. Check the entire view against
the original allocation when publishing a constant reference, even if the
program never reads its fields. See the [cast](../../validation/suite/rust-unsafe-semantics/tests/spec/raw-shared-reference/packet-cast.rs)
and [union](../../validation/suite/rust-unsafe-semantics/tests/spec/union-reference-views/packet-union.rs) examples.

Use the [union length check](../../validation/suite/rust-unsafe-semantics/tests/spec/union-borrows/length-byte-valid.rs)
to test constant evaluation. On the target, writing `0xab` to byte 1 of a
zero word makes its high byte 171. Use that byte as an array length and
repeat with a different expected length.

## Run the tests

Use the rust-procedural-lowering `rustgm --emit-lowir` interface. Run the rust-unsafe-semantics test target from
the repository root.

```sh
make validation FEATURES=rust-unsafe-semantics
```

Use the [rust-procedural-lowering backend procedure](../rust-procedural-lowering/README.md#run-the-tests-and-an-executable)
for executable cases. The manifest declares input preludes where needed, so use
the test target for exact results on those cases.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
