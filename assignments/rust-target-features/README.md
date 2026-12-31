# Target features and assembly

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-target-features/tests/) · [78 cases](../../validation/suite/rust-target-features/tests/manifest.json)

> This lesson also runs programs over the original standard library. [Set up its sources](../rustgm.md#original-sources) first.

The [graded suite](../../validation/suite/rust-target-features/tests/manifest.json) contains 78 course cases. Run
`make validation FEATURES=rust-target-features` from the repository root.

Implement the typed target-feature, vector layout, and assembly rules
for the course's Linux x86-64 target. Use the pinned CPPGM backend and
its verified capabilities. Extend [rust-core-bootstrap’s target support for
core](../rust-core-bootstrap/README.md#required-target-support-for-core) to the remaining
feature, operand, and calling-convention cases.

## Target features and function pointers

When two functions meet at a function pointer, check the features
available in the body that forms it. A safe function requiring AVX
can join an ordinary safe function as a safe pointer [inside an AVX2
body](../../validation/suite/rust-target-features/tests/spec/target-features/join-enabled.rs). Calling the inferred
pointer [without those features](../../validation/suite/rust-target-features/tests/spec/target-features/join-disabled.rs)
requires an unsafe context.

[`#[inline(always)]`](../../validation/suite/rust-target-features/tests/spec/hosted-inlined-feature-functions/main.rs)
may stand on a function with `#[target_feature]` since Rust 1.101. Inline it into
callers that have all of its features. Any other caller gets a call, for the
instructions of the body are not available there.

A C function takes a 256-bit or 512-bit vector in a register that needs AVX or
AVX-512F. Refuse a [definition or a call](../../validation/suite/rust-target-features/tests/spec/hosted-wide-vector-calls/main.rs)
of one in a function without the feature: its two sides could disagree about the
register. Look at how each parameter and the result travel, not at their types. A
Rust function passes these vectors in memory and needs nothing. A call that a
constant condition rules out isn't checked.

[`#[target_feature()]`](../../validation/suite/rust-target-features/tests/spec/hosted-no-features-named/main.rs)
names no feature, so its function can be called from anywhere. That is worth a
warning. It still is an attribute of its function: on x86, reject it like any other
on a safe method of a trait or of a trait's impl.

[`#[optimize(size)]`, `#[optimize(speed)]` and `#[optimize(none)]`](../../validation/suite/rust-target-features/tests/spec/hosted-optimize-attribute/main.rs)
ask for a trade-off in one function with a body. Check the single argument and the
owner, and reject `none` together with `#[inline]`. The attribute is a hint and
cannot change what the program does. For `none` it is enough to keep the function
out of its callers. Its own code may still be optimized. A
[closure](../rust-closures/README.md#attributes-of-a-closure) can have the attribute too.

## Features of a whole crate

`-C target-cpu` gives all of a crate's code the features of a processor, and
`-C target-feature` adds and removes some, in order. A feature comes with those that it
implies. It leaves with those that imply it: `-avx` takes `avx2` away too. The
[same program for several processors](../../validation/suite/rust-cargo-builds/tests/direct/processor.rs)
shows where the set counts:

- `cfg(target_feature)` holds for the stable features of the set, and with it
  `is_x86_feature_detected!` is `true` without asking the processor
- every function has the registers of the set, for `asm!` and for the vectors of C functions
- an operation such as `mul_add` may use an instruction of the set. `floor` and its relatives
  have [one from SSE4.1 on](../../validation/suite/rust-target-features/tests/spec/hosted-rounding-instructions/main.rs)
- a [count of bits](../../validation/suite/rust-target-features/tests/spec/hosted-counting-instructions/main.rs)
  is one instruction with `popcnt`, `lzcnt` or `bmi1`, which unlike `bsf` and `bsr` counts the
  bits of a zero too. Look at the features of the function that calls `count_ones`: the
  method is a function of its own, and has only those of the crate
- a call of a function with `#[target_feature]` is still safe only in a function that lists
  its features

Keep a table of each processor's features. rustc's `--print cfg -C target-cpu=NAME` is the
reference. Refuse the names that you don't know, and a set without the features that your
calling convention or your instructions need, such as `sse2` or `neon`. If you ignored one,
the program would be for another processor than its author thinks.

## Broader target closure

Complete the target configurations, operand and modifier forms, explicit
register aliases, ABI clobbers, labels, symbols, global and naked assembly,
and unwind restrictions required by the selected profile. Check active
features and target-specific declarations against real target facts.
Architecture-specific feature requests and backend capability queries
do not change the configured target.

A [naked function](../../validation/suite/rust-target-features/tests/spec/hosted-naked-library/main.rs) is its block alone: emit
the block under the function's name, with no frame and no parameters stored. Its
own crate compiles it once. A generic one's block goes into the metadata with its
`const` and `sym` operands, and each instance has its own. Nothing can inline
it, so [reject `#[inline]`](../../validation/suite/rust-target-features/tests/spec/hosted-naked-inline-reject/main.rs) and
`#[track_caller]`, as well as a [`const`](../../validation/suite/rust-target-features/tests/spec/hosted-naked-const-reject/main.rs)
one. It can take [variadic arguments](../../validation/suite/rust-target-features/tests/spec/hosted-naked-variadic/main.rs)
by any convention of C. A body may hold a block for each target, with
`#[cfg]` on it: [one must be left](../../validation/suite/rust-target-features/tests/spec/hosted-naked-bodies-by-configuration/main.rs)
after configuration. Look for it there, not in the source.

In Intel syntax the [displacement of an address](../../validation/suite/rust-target-features/tests/spec/hosted-intel-addresses/main.rs)
may stand before its brackets, as in `-8[rdi]` or `{table}[rip]`. A `const` or
`sym` operand goes into the text as it is, so it can be a term of that sum. A
symbol without brackets is the memory at its address, not the address.
A shift binds [less closely than a sum](../../validation/suite/rust-target-features/tests/spec/hosted-intel-expressions/main.rs)
there, so `1 + 2 << 3` is 24. The width comes before a segment, and `.` is no
address. A number added to a label or a branch target counts from it in bytes. The `$` that marks
an immediate in the other syntax may stand before any term here, and means nothing.

Operands may [select an encoding](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-operand-forms/main.rs):
`movabs` of the accumulator takes a 64-bit address, and `nop` takes one operand of
two to eight bytes just to fill space.

[Vector and string instructions](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-vector-forms/main.rs)
have operands that decide more than their registers. Memory often has fewer bits than
the register beside it: 16 for `pmovsxbq`, 64 for `cvtps2pd`. Check that size if the
template writes one. `cvtsi2sd` reads 32 or 64 bits, so in Intel syntax the operand has
to say how many. `pextrw` to a register and to memory are different encodings, and
`cmpsd` is a comparison of numbers or of strings. A comparison can also be part of the
name: `cmpltps` is `cmpps` with a 1. SSE names eight of them, AVX 32. The operands of a
string instruction are the ones it uses anyway, and add nothing but the segment of the
source.

The name of an instruction for a [lane of a wide register](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-lanes-and-tiles/main.rs)
has the lane's elements: `vextractf32x8` gives eight of 32 bits, so its result is a
`ymm` register or 256 bits of memory. The tiles of AMX, `tmm0` to `tmm7`, are registers
of their own. Memory for a tile always has the byte for an index register, which holds
the distance of its rows, and is not relative to `rip`. The three tiles of a product
have to differ.

A name may [contain `$`](../../validation/suite/rust-target-features/tests/spec/hosted-names-with-dollar-signs/main.rs)
after its first character, though a `$` in front marks a number in AT&T syntax. The C
library of macOS has such names.

A template may hold the [directives of an assembly file](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-directives/main.rs):
`.set` for named numbers, tables of distances between labels, and storage of its own.
It is then assembled as a file would be, and its parts are placed where the function
and the other sections are. A tracing library uses this to [record its trace points](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-section-groups/main.rs)
in a section of their own. What all records need is defined once per object, inside of
`.ifndef`, and once per program, in a `comdat` section group.

Jumps between the labels of one template have the [shortest encoding](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-jump-lengths/main.rs)
that reaches, which a program can see by subtracting addresses.

Assembly reaches [thread-local storage](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-thread-locals/main.rs)
by relocations that a symbol carries: `fs:[symbol@TPOFF]` is the variable of the
running thread, and `[rip + symbol@GOTTPOFF]` holds the same distance.

With `asm_const_ptr`, a `const` operand may be a
[thin pointer](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-pointer-constants/main.rs).
No number is known for it before the program is linked, so the template gets the
symbol of the object or function, followed by the distance from its start. A
pointer that comes from an integer, or that points to a value without bytes, is a
number. A function item or closure becomes a function pointer first. A wide pointer
does not fit, neither here nor in a register.

An `f16` in a register is [its 16 bits](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-half-floats/main.rs).
Vector registers have no move of that size, so 32 bits are moved and the
upper ones ignored: an output is written to a word of its own first, or it would
overwrite what follows the `f16`.

Functions of [`extern "custom"`](../../validation/suite/rust-target-features/tests/spec/hosted-custom-convention/main.rs) keep to a
convention that only their assembly knows. Give the convention its own type
identity. Its functions are `unsafe` and have
[no parameters and no result](../../validation/suite/rust-target-features/tests/spec/hosted-custom-signature-reject/main.rs). They
are foreign or [naked](../../validation/suite/rust-target-features/tests/spec/hosted-custom-definition-reject/main.rs), and
[Rust cannot call them](../../validation/suite/rust-target-features/tests/spec/hosted-custom-call-reject/main.rs). Their pointers are
values like any other, and an assembly block can call them through a register or
a `sym` operand.

For [128-bit vector operations](../../validation/suite/rust-target-features/tests/spec/hosted-vector-operations/main.rs),
keep vector arguments and results in vector registers where the Rust
calling convention permits. Broadcast a lane with word operations and
an unpack. Resolve constant shuffle indices during lowering, combine
adjacent lanes into runs, and keep masks in packed form through
comparisons and bitwise operations. Check results on both constant and
runtime inputs. For a [target intrinsic](../../validation/suite/rust-target-features/tests/spec/hosted-sse41/main.rs),
use the instruction's register class and respect each assembly operand's
storage flags. A 128-bit vector returned directly still uses XMM0.

For [vectors of `f16`](../../validation/suite/rust-target-features/tests/spec/hosted-half-lanes/main.rs),
move lanes as their bits and convert each lane as the scalar cast does.
In a function that enables `f16c`, use its instruction for four or eight
lanes to or from `f32`. [Compute each lane](../../validation/suite/rust-target-features/tests/spec/hosted-half-arithmetic/main.rs)
as a single `f16`, and round each step of an ordered sum or product.

The inputs of a block [arrive at once](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-inputs-in-a-cycle/main.rs).
With `in("rsi") a, in("rdi") b, in("r10") d` in a function that has `a` in RDI
and `b` in RSI, the first two change places. If your compiler does that through
R10, it has to load `d` afterwards.

Vector registers of `asm!` also hold [128-bit integers](../../validation/suite/rust-target-features/tests/spec/hosted-wide-assembly-operands/main.rs)
since Rust 1.99. A general register has no form for them.

## Jumps out of assembly

The template of `asm!` can jump to a `label` operand, whose block is code of the
function:

```rust
unsafe {
    asm!("test {:e}, {:e}", "jz {}", in(reg) value, in(reg) value, label { return None; });
}
```

Control leaves the assembly at its end or at one of the labels. Compile it as a
`match` on the number of the exit, and moves, borrows, drops and loops follow
from what you have:

```rust
match exit_of_asm { 1 => { return None; } _ => () }
```

In LowIR a label operand is an `i32` constant with a label alternative. The
block has one more output, which receives the constant of the label that was
taken, or 0 at the end. Write `asm goto` in C++ and look at `cppgm --emit-lowir`.

Mind these points. [Each `cfg`](../../validation/suite/rust-target-features/tests/spec/hosted-label-refusals/main.rs)
of `hosted-label-refusals` breaks one:

- The block is a safe context, although it stands within `unsafe`.
- Its value is `()`. The assembly has the type `!` only with `noreturn` and if each
  block ends in a *statement* that diverges. `label { return 5 }` has a tail, of type
  `()`.
- With `noreturn` there is no way to the end, but the labels are still taken.
- Outputs have their values at every exit. rustc wants the feature
  `asm_goto_with_outputs` for outputs beside labels.

[`hosted-assembly-labels`](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-labels/main.rs)
runs all of this, with a generic function from another crate.

## Tool surface

Compile through the typed LowIR pipeline and link against the pinned
backend. Report an unavailable backend operation separately from an invalid
Rust assembly invocation.

The selected LLVM declaration inventory is an analysis-only report. Write it for
`--emit-lowir --export-census FILE --target-intrinsics`, one line for each `llvm.x86` declaration
of the crate, and exit with status 1. The
[capability profile](../../validation/suite/rust-target-features/tests/target-capabilities.json) lists
the operations of the original `core` that the backend lacks. A recognized entry has a typed
operation selector. It does not by itself prove that a call was reached or
qualified for execution.

## Check your implementation

In the [SIMD arithmetic tests](../../validation/suite/rust-target-features/tests/spec/simd-arithmetic/arithmetic.rs),
check unequal lanes for both `simd_minimum_number_nsz` and
`simd_maximum_number_nsz`. If the operands are `-0.0` and `+0.0`, either
sign is valid for these two intrinsics. Compare the numeric result on
that tie. Keep bitwise checks for instructions that specify which operand
wins, such as x86 `MINPS`.

Check the [unavailable RTM intrinsic](../../validation/suite/rust-target-features/tests/hosted-unavailable-rtm.json)
at compile time. The pinned rustc accepts the source. The course compiler
must diagnose the unsupported intrinsic before linking. This case does
not require a CPU with transactional memory.

To isolate the text or hosted checks, replace `test` in
`make -C validation/suite/rust-target-features test` by `test-manifest` or `test-hosted`. Pass
`CASE=tests/target-capabilities.json` for the target profile. The full `test`
target requires all three.

Your compiler must accept or reject every fixture as specified, even when
your CPU lacks an instruction. The hosted check compiles and links every
positive fixture. It runs each program
when all required CPU flags are available. For example, an AVX2-only machine
can check AVX-512 code generation. A second machine with the required flags
also checks its behavior. The runner counts the programs that it only compiled. A failed
build or a mismatch on a supported case fails the check.

The library calls LLVM's intrinsics for
[packs, averages, high products and shifts by a count per lane](../../validation/suite/rust-target-features/tests/spec/hosted-vector-packs-and-shifts/main.rs).
Each is one instruction. A pack saturates and works on every 128-bit part by
itself. A shift by the lane's width or more leaves zero, or the sign of an
arithmetic one. The program compares each result with the same operation on
scalars, also [in AVX-512](../../validation/suite/rust-target-features/tests/hosted-vector-packs-and-shifts-avx512.json).

The [timestamp intrinsic](../../validation/suite/rust-target-features/tests/spec/hosted-timestamp-pair/main.rs)
produces a 64-bit counter and a separate 32-bit auxiliary value.
Preserve both outputs when the wrapper is called through a function
pointer. Each register writes its own field before the pair is passed
back to the caller.

The [AVX-512 intersection cases](../../validation/suite/rust-target-features/tests/spec/hosted-avx512-intersection/main.rs)
produce two masks. Check the pair of 8-bit masks and the pair of 16-bit
masks. If the pair travels in a single return register, write the masks
at their field offsets and pack the result. Only an indirect return adds
an output pointer before the vector arguments. Compile all six forms even
when the host CPU cannot execute them.

A [packed multiply-add](../../validation/suite/rust-target-features/tests/spec/hosted-avx-packed-fma/main.rs)
uses three explicit YMM registers. Read the old destination before the
write. Compute the product with the second operand and add the third
operand in each of the eight lanes.

The [loops over 32 bytes](../../validation/suite/rust-target-features/tests/spec/hosted-registers-of-32-bytes/main.rs)
use AVX2 intrinsics in functions that enable the feature. Two operations on 16
bytes give the right answer. If LowIR says which functions have the feature
(`avx2=yes`), the optimizer can make one of the two. Code that does not enable
the feature must not get such an instruction, also not by inlining. With
`-C target-cpu=x86-64-v3` all of the crate's code has the feature, closures and
drop glue too. [This program](../../validation/suite/rust-cargo-builds/tests/direct/processor.rs)
searches 32 bytes at a time in a function without an attribute.

In the [wide SIMD memory operations](../../validation/suite/rust-target-features/tests/spec/simd-arithmetic/arithmetic.rs),
temporaries of the same layout can share a stack slot when their live
ranges are disjoint. Keep all vector lanes, masked memory effects and
control flow unchanged. A reference into a slot keeps the slot live.

Exercise side effects, aliased outputs, uninitialized inputs, divergence,
feature restrictions, constants, symbols, and ordinary code without
assembly. Observe executable results and instruction selection. Use an
independently compiled caller when checking the C ABI.

The [target-closure suite](../../validation/suite/rust-target-features/tests/units/target-closure.json) includes
independent C observers for explicit register aliases, tied operands of
different types, C ABI clobbers, global and naked assembly, and special clobber
classes. It also checks SIMD arithmetic and rejects invalid operands.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
