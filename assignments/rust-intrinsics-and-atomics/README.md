# Intrinsics and atomics

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-intrinsics-and-atomics/tests/) · [633 cases](../../validation/suite/rust-intrinsics-and-atomics/tests/manifest.json)

Extend the typed places and safety checks from [rust-unsafe-semantics](../rust-unsafe-semantics/README.md)
with memory intrinsics, volatile access, and `AtomicU32`. Use Rust 1.101.0,
edition 2024, on Linux x86-64 with checked arithmetic and aborting panics.
The [rust-intrinsics-and-atomics manifest](../../validation/suite/rust-intrinsics-and-atomics/tests/manifest.json) defines the memory and atomic
kernels. rust-frontend-acceptance carries the broader intrinsic families and symbolic transport
requirements.

## Memory operations

Select the canonical `core::ptr` and `std::ptr` operations by declaration
identity. Keep their safety and constant eligibility separate. Direct and
reified calls must select the same typed operation.

- Implement `read` and `write` at their selected `Sized` types, including
  owned non-Copy values. A read takes an owned snapshot without marking the
  source place moved. A write consumes the incoming value and does not
  destroy the overwritten value. The caller must observe the operation's
  ownership preconditions.
- Implement `read_unaligned` and `write_unaligned` with the same transfer
  semantics. Relax alignment for that one operation. A later dereference
  or reference formation checks its own alignment.
- Implement `copy_nonoverlapping`, overlap-safe `copy`, and `write_bytes`
  as counted transfers. Evaluate their operands once, preserve source
  bytes when the regions overlap in `copy`, and leave overwritten storage
  undropped. A transfer of zero bytes performs no load or store. Preserve
  the address and alignment rules for the selected operation. In a constant,
  every counted pointer must be aligned for its type, that of `write_bytes`
  [for a count of zero](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/byte-fill/packed-field-zero.rs)
  too. [Elements without a size](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-empty-elements/main.rs)
  are zero bytes for every count, even `usize::MAX`. The
  [union copy](../../validation/suite/rust-intrinsics-and-atomics/tests/overlapping-memory-native/nonoverlap-invalid-bool-control.rs)
  copies a byte through pointers to `bool` and inspects the result as a
  byte. Loading it as a Boolean would lose bits.
- For supported constant transfers, use symbolic storage. Check the selected
  range, lifetime, write permission, and const context. Preserve initialized
  byte masks and symbolic provenance on raw transfers. A typed load checks
  that the selected bytes are initialized and form a valid value.
- In a [constant transfer](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-interior-transfers/main.rs)
  through a shared borrow, check the destination against the original
  allocation. A write inside an `UnsafeCell` can update its contents.
  The bytes before and after the cell remain protected. Check the whole
  range again after a pointer cast or offset.

- Exercise [ordinary and volatile transfers](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-compact-bytes/main.rs)
  on a record containing a byte array. Keep both neighboring bytes intact.
  Passing the record to a function through a pointer must preserve the same
  bytes as a direct call, even for sizes such as three or fifteen bytes.

- An [atomic operation through a pointer](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-atomics-through-pointers/main.rs)
  can read and write a local that the function also uses by its name. Once the
  address was given away, a plain store to the local has to be done before the
  operation, and a plain load after it sees the result.

- Support the graded scalar `read_volatile` and `write_volatile` types,
  including thin pointer values. Keep ignored reads observable. Volatile
  calls require unsafe permission and are runtime-only, even in an
  unevaluated branch of a const body. Reifying a callable and calling it
  during constant evaluation are separate checks.

For a source-declared `transmute`, diagnose raw-pointer to integer
transmutes in const functions and associated constants according to the
scoped `ptr_to_integer_transmute_in_consts` level. Keep the transmute's
safety, size and constant-evaluation checks in force.

Lower a [direct transmute](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-direct-transmute/main.rs)
at the call site. Evaluate the input once, even when it has size zero.
Preserve the bit pattern and pointer provenance. A scalar that already
has the result representation can keep its value. Use storage with
sufficient alignment when the representations differ, and give aggregate
results their own bytes. Moving the input suppresses its destructor.
The result still drops normally. Keep a callable body for a use that
needs the intrinsic's address.

Decide [`assert_inhabited`, `assert_zero_valid`](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-initialization-checks/main.rs)
and `assert_mem_uninitialized_valid` for each instance's type. `mem::zeroed` and
`MaybeUninit::assume_init` call them. A type that passes needs no code. For
`!`, an empty enum or a reference, call core's `panic_nounwind` with a message
that names the type, and end the block. Look into structs, tuples and an enum
that can only hold one variant, but not into arrays, unions or the fields behind
a tag. In a constant the same check is
[an error](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-uninhabited-constant-reject/main.rs).

Use the [rust-language-hooks helper naming rule](../rust-language-hooks/README.md#iteration) for emitted
intrinsic bodies. Check a function address and a direct call to the same
instance. Two units can both have a helper numbered zero. Inspect their
object files with `nm -g` to check that neither exports the private helper.

## Lowering the hosted operations

The library's [complex numbers](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-complex-helpers/main.rs) call `__mulhc3`,
`__mulsc3`, `__muldc3`, `__multc3` and the matching `__div` functions, which a compiler's
runtime supplies for C. Compute the plain formula first. Only if both parts are NaN,
look at the operands: when one is infinite, replace infinities by signed ones and
NaNs by signed zeros, and compute again.

For [row sizes](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-row-sizes/main.rs), use the high word
of the widened unsigned product as in [rust-procedural-lowering](../rust-procedural-lowering/README.md).
An overflowing multiplication returns the low word and a flag, even
when ordinary arithmetic checks are disabled. Check zero, both operand
orders and the first row count whose byte size exceeds the word.
Cloning a vector of empty rows should skip the element copies.

For [bit scans](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-bit-scans/main.rs), a narrow operand
can be widened to a supported word and supplied with a sentinel bit.
The zero result must be the operand's original width. Use the nonzero
intrinsic's precondition only where it holds. A 128-bit input can be
split at the word boundary.

Lower [byte swaps](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-byte-swaps/main.rs) to `unary bswap`,
not to shifts and masks: the processor has an instruction for it, and the
optimizer sees one operation. Swap a 128-bit integer as two halves.

A [masked pointer](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-pointer-masks/main.rs)
(`ptr_mask`) is the address with bits cleared. It is a pointer to the same object still, so
don't go through an integer that the optimizer knows nothing about.

A [square root](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-square-roots/main.rs)
is `unary sqrt`. The C library's `sqrt` gives the same number, but may also
set `errno`, so the optimizer has to leave a call of it alone. A call in a
loop also costs the registers that it doesn't preserve.

[Rounding](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-rounding/main.rs) down, up, toward
zero and to the even neighbor is one instruction on AArch64 and WebAssembly:
`unary floor`, `ceil`, `ftrunc` and `nearest`. An x86-64 processor has it with
SSE4.1, so without that feature call the C library. `round` sends a half away from zero, for which only
AArch64 has an instruction. Keep the sign of a zero result: `(-0.5).ceil()` is
`-0.0`.

The [algebraic float methods](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-algebraic-floats/main.rs)
allow a compiler to regroup operations. Performing each one as written is
always correct, at runtime and in a constant.

In [memory routines](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-memory-routines/main.rs), distinguish
overlap from proven disjointness. Use a fixed object copy for a suitable
constant disjoint transfer. For dynamic counts, use the platform memory
routines with the C calling convention. Keep zero-byte operations safe,
copy the bytes of raw storage without interpreting them as typed values
and retain the effects of volatile operations. Mark the runtime
declarations for `memcpy`, `memmove`, `memset` and `memcmp` with
`unwind=no` and `linkage=c` in the listing and the native object path.
This fact belongs to the compiler's calls to these routines. A Rust
wrapper can still panic while validating its arguments.

[Pointer facts](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-parameter-facts/main.rs) must follow from
the type and the calling convention. A pointer to a known-size object
may describe its extent. A unique argument or a fresh result place may
also describe exclusive access. Check interior mutability and pinning
before granting either fact. Raw pointers, empty objects and dynamically
sized pointees require separate treatment. A [recursive or deeply nested type](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-nested-parameter-facts/main.rs)
is pinned only if a value inside it is. Remember that answer only when it
is final: one that a depth limit or an unfinished search gave would make
the output depend on which type is asked about first.

[Objects passed by value](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-objects-that-calls-give-back/main.rs)
belong to the callee, and the place of a result belongs to the caller again
after the call. No valid program reads or writes through a pointer to either
that the callee kept. State `unkept=yes` on both, so that the backend can use
their place in the frame again. A reference has no such promise: a function can
return it or store it.

The library can also [state that an owner is `Unpin`](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-unpin-owners/main.rs)
whatever it points to, as `Box`, `Rc` and `Arc` do. Then a `Box<dyn Shape>`
inside a value does not pin it. Such an impl says nothing of the values that
the owner holds itself. For those, rustc also asks for `UnsafeUnpin`, which a
`PhantomPinned` lacks. Follow an impl only if it holds for every type:
`impl<F: Unpin> Unpin for PollFn<F>` depends on `F`.

An [integer that cannot have every bit pattern](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-value-limits/main.rs)
says so where it is read and where a function takes it. A `char` is below
0x110000 and the tag of an `enum` with three variants below 3. State it as
`below` on the load and on the parameter. The byte of a `bool` is below 2, so
the optimizer need not cut it to one bit. A niche moves the limit: the byte of
an `Option<bool>` is below 3. A type with a negative discriminant has no such
limit, nor has a `NonZeroU8`, which can have every value but the lowest. A
`MaybeUninit<Kind>` can hold any byte, so say nothing of it even though a
`Kind` has the same size. A local variable needs it as much as a place behind a
pointer: a `match` on a copy of a value tests the tag in the copy, and the
optimizer replaces that read by one of the original.

An [element's address](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-element-addresses/main.rs)
is the array's address plus the index times the element's size. For a
checked index and for `offset`, both ends lie in one allocation, which has
at most `isize::MAX` bytes. State that the product does not wrap and that
the address is in bounds. `arith_offset` gives no such promise. The distance
of two pointers into one array is an exact multiple of the element's size.
`unchecked_add` does not wrap in the signedness of its type, so state that
only where the operation in the listing has the same signedness. For a product
there is an unsigned statement too: write that of `unchecked_mul` on a `usize`
as `mul exact`. A vector computes the bytes it gives back in this way.

A [part of a value](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-field-addresses/main.rs)
lies in the value's allocation too: a field, the payload or tag of an enum,
or an element at a constant index. State it for each such address, also for
`&raw const (*pointer).field`. A WebAssembly load has an offset of its own that
cannot wrap, so only with this fact can it take over the field's offset.

`abort` and its alias `abort_immediate` are
[a trap that has to stay](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-traps-that-stay/main.rs).
Call `cppgm_builtin_trap`, as C++ does for `__builtin_trap`, and then end the block.
A block with nothing but `unreachable` promises the optimizer that no execution
gets there, and it removes the check in front. `Arc` and `Rc` depend on that check
before their counts could overflow.

`return_address!` is [where its function will return to](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/hosted-return-address/main.rs).
`frame_address` in LowIR is the frame pointer, which it makes the function keep. The
caller's frame pointer is stored there, and the return address in the next word. On
WebAssembly the program cannot see return addresses, so the result is null.

## AtomicU32

Resolve the canonical `AtomicU32` and atomic `Ordering` identities. The
atomic has its private `u32` storage and a const `new` function. It is
neither Copy nor Clone. Shared references can access the atomic while
ordinary storage and promotion rules still apply. A match on the external
non-exhaustive `Ordering` needs a catch-all arm.

Translate Rust's ordering values explicitly to the backend operation's order
encoding.

| Operation | Allowed orderings |
| --- | --- |
| `load` | Relaxed, Acquire, SeqCst |
| `store` | Relaxed, Release, SeqCst |
| `swap` and all graded `fetch_*` methods | Relaxed, Acquire, Release, AcqRel, SeqCst |
| Compare-exchange success | Relaxed, Acquire, Release, AcqRel, SeqCst |
| Compare-exchange failure | Relaxed, Acquire, SeqCst |

Apply the scoped `invalid_atomic_ordering` lint to direct method calls
using disallowed order variants. An invalid order that reaches execution
aborts. All atomic memory operations in this assignment are runtime-only.
Keep normal receiver alignment and argument-evaluation rules.

Return the previous value from exchange and fetch operations. When the backend
returns the new value for add-and-fetch, recover the old value using wrapping
`u32` arithmetic on the captured result. Use the compare-exchange operation's
observed value to construct the selected `Result<u32, u32>` variant. These
operations need no extra read of the atomic. The weak form may use the strong
operation for this profile.

For bitwise and min/max fetch operations, keep the expected value in the
compare-exchange scratch. A failed attempt updates it and retries without
reevaluating source operands. A successful attempt returns the observed
old value. Even unchanged desired bits require the atomic operation. Min
and max compare unsigned `u32` values. The
[compare-exchange example](../../validation/suite/rust-intrinsics-and-atomics/tests/spec/atomic-cas-native/strong-matrix.rs)
exercises the legal success and failure orders.

## Run the tests

Use rust-procedural-lowering's `rustgm --emit-lowir` interface. Run the rust-intrinsics-and-atomics test target from
the repository root.

```sh
make validation FEATURES=rust-intrinsics-and-atomics
```

Use [the rust-procedural-lowering backend procedure](../rust-procedural-lowering/README.md#run-the-tests-and-an-executable)
for executable cases. The student grader checks the declared runtime
outcome and exact diagnostics. Include input preludes for memory observers.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
