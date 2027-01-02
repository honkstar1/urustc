## CPPGM Programming Assignment 33 (`lowiropt`)

### Overview

PA33 adds the first explicit optimization stage to the compiler. The new tool,
`lowiropt`, reads PA8 LowIR text, applies a deterministic optimization
pipeline selected by `-O0`, `-O1`, `-O2`, or `-O3`, and writes LowIR text.

The same LowIR optimizer is also reached from `cppgm` when source programs
are compiled with `--emit-lowir -O1`, `--emit-lowir -O2`,
`--emit-lowir -O3`, or through the ordinary compile/link driver at an
optimization level.

### How PA33 Is Specified

This README separates three kinds of statement, and the course suite is
built the same way.

- The **contract** is what every implementation must do: the command line,
  the LowIR it reads and writes, the behaviour it must preserve, and the
  object path that must accept its output.  Command Line, Output Format,
  Error Handling and Validation Modes are the contract.
- The **quality bar** is what the output must reach on the course fixtures:
  the outcome and the size envelope each fixture states in its
  `x.ref.expect` sidecar, and the lowering floor.  The Quality Bar section
  is normative.
- The **design notes** discuss algorithms, proofs and tradeoffs. They are
  advice, not additional requirements. A different optimizer that meets the
  bar is correct; a course fixture never compares its output shape with the
  reference implementation's.

Run `make test` from this assignment directory to check the course contract.
See [Testing and references](../TESTING_AND_REFERENCES.md) for selecting tests.

### Prerequisites

You should complete PA32 before starting this assignment.

The kernel quality checks require Python 3, GCC and Valgrind's Cachegrind on
Linux x86-64, in addition to the ordinary course tools.

You will reuse:

- the PA8 LowIR syntax and semantics
- the PA10 through PA32 source-to-LowIR lowering pipeline
- the PA24 native backend, PA25 driver, PA9 ABI naming, and PA26 host-runtime path
- the PA32 hosted compiler driver surface

### Starter Kit

The starter kit supplies:

- `pa33/Makefile`
- `pa33/lowiropt.cpp`, linked to the editable `dev/lowiropt.cpp`
- a student-editable `dev/lowiropt.cpp` starter scaffold
- shared compiler support under `dev/src/`
- test directories under `pa33/tests/`
- harness scripts under `pa33/scripts/`
- checked-in `.ref` and `.ref.exit_status` files for the tests

The expected implementation work is in `dev/lowiropt.cpp` and shared optimizer
or driver support under `dev/src/`, especially the LowIR optimizer and
optimization-level plumbing. Reuse your PA8 LowIR reader/writer and later
driver implementation; the supplied harness does not implement these passes.

Use `lowiropt-ref` to inspect example output.
The harness checks the contract sidecars and quality envelopes.

### Command Line

`lowiropt` accepts exactly one optimization level, one output path, and one or
more LowIR input files:

```sh
lowiropt -O0 -o <outfile> <lowirfile>...
lowiropt -O1 -o <outfile> <lowirfile>...
lowiropt -O2 -o <outfile> <lowirfile>...
lowiropt -O3 -o <outfile> <lowirfile>...
```

`--help` and `-h` print usage information and exit successfully.

Both `lowiropt` and the source driver enable [folding identical
functions](#identical-functions) at `-O2`, `-O3`, `-Os` and `-Oz`. Use
`-fno-merge-functions` to disable it or `-fmerge-functions` to enable it
at `-O1`. The last explicit folding flag wins, even if the level follows it.
`-O0` always skips optimization.

PA33 also requires the source driver to route these options through the same
optimizer:

```sh
cppgm --emit-lowir -g0 -O1 -o <outfile> <srcfile>...
cppgm --emit-lowir -g0 -O2 -o <outfile> <srcfile>...
cppgm --emit-lowir -g0 -O3 -o <outfile> <srcfile>...
cppgm --emit-lowir -gline-tables-only -O1 -o <outfile> <srcfile>...
cppgm --emit-lowir -gline-tables-only -O2 -o <outfile> <srcfile>...
cppgm --emit-lowir -gline-tables-only -O3 -o <outfile> <srcfile>...
```

The ordinary `cppgm -c` and link-driver paths must also accept `-O0`, `-O1`,
`-O2`, and `-O3` and use the same LowIR optimization level before object
generation. As with GCC and Clang, omitting `-O` selects `-O0`; optimization
must be requested explicitly.
Compile mode must also accept serialized LowIR text as an input:

```sh
cppgm -c -O0 -o <objfile> <lowirfile>
cppgm -c -O1 -o <objfile> <lowirfile>
cppgm -c -O2 -o <objfile> <lowirfile>
cppgm -c -O3 -o <objfile> <lowirfile>
```

This LowIR object input mode parses LowIR text, runs the same object-prep and
optimization path used by source object compilation, and writes the same
host-compatible relocatable object format.

### Output Format

`lowiropt` writes LowIR text to `<outfile>`. The output must remain valid LowIR
and must preserve the behavior of every defined input program.

The optimizer works on the same LowIR program representation that the object
path consumes. It may use typed internal data structures, but optimized output
must serialize back to valid LowIR, and object generation at a chosen
optimization level must not require extra semantic facts unavailable from that
optimized LowIR text.

This LowIR/object boundary is required in PA33. A correct compile path
may keep LowIR in memory for speed, but it must not pass private frontend or
semantic side data around the serialized LowIR representation. If object
emission needs a fact after optimization, that fact must either be represented
in LowIR or derived again by the object-lowering layer from LowIR. The direct
`cppgm -c` source object and the object produced by `--emit-lowir -O0`
followed by `cppgm -c -O<level>` on that LowIR file should therefore match
for the same source, flags, and optimization level.

This durability rule includes PA27 global section placement. A token-safe GNU
section attribute is serialized as global `section=<name>` metadata and must
survive `-O0` through `-O3`. The replayed object must keep the global in the
same named ELF section and keep relocations originating in that section aimed
at the same symbols; direct/replayed byte equality alone is not the feature
definition.

PA33 adds one source attribute, GNU `cold` (also `__cold__` and
`[[gnu::cold]]`): the function is unlikely to run. The C++ lowering states
it as `cold=yes` on the function's declarations and definition (see
`../pa8/lowir.md`, "Facts The C++ Lowering States"), and `__has_attribute`
answers 1 for `cold` and `__cold__`. The flag is a hint. A call of a cold
function, and the path that reaches it, are rarely executed; the cold
function itself is optimized for size. `tests/driver/o0` compares the
stated fact, and `tests/driver/o2` bounds what the optimizer does with it.

Your output must be deterministic and follow the [LowIR format](../lowir/lowir.md).
Optimization may change instructions and control flow while preserving their
meaning, including initialization, destruction, volatile accesses and cleanup.
`-O0` preserves semantic content without optimization. At higher levels, the
fixture expectations define the required simplifications and size bounds; the
choice and order of passes are yours.

### Error Handling

The tool must fail with a nonzero exit status when:

- no optimization level is provided
- `-o` is missing or has no following path
- there are no input files
- an input file cannot be read
- the input is not valid LowIR
- the output file cannot be written

For failure cases, diagnostics only need to be useful to a developer; exact
diagnostic text is not part of the grading contract. The contents of the
output file after a failed run are undefined.

### Quality Bar

The levels have this contract.  `-O0` parses the input program, preserves all
semantic content, and writes the canonical LowIR dump without running
optimizing transforms.  `-O1`, `-O2` and `-O3` each write valid LowIR that
preserves the behaviour of every defined input program; each higher level
may do everything the lower one does and more.  What the levels do is
your design.

When moving an address calculation closer to its uses, check both control
flow and the order of the printed blocks. Every ordinary use of a temporary
must follow its definition in the text, even if the definition dominates
the use. Phi inputs refer to incoming edges and may name later definitions.
The [reverse layout case](tests/regression/o3/711-shared-address-in-reverse-layout.t)
reads a byte only when all three guards succeed.

For each LowIR or `--emit-lowir` driver fixture `x.t`, the course checks:

- the tool's exit status agrees with `x.ref.exit_status`;
- a successful output passes the LowIR structural validator;
- the output meets every predicate in its `x.ref.expect`
  (`../scripts/expect_ir.pl`);
- the output lowers through the object path at `-O0`
  (`cppgm -c -O0 x.lowir`) whenever the input does.  `make test` sets
  `CPPGM_LOWER_CHECK_APP` so the harness runs that floor; an optimizer's
  output is not correct until the backend accepts it;
- the optimized program behaves as the input's: both are built through the
  reference backend (`lowir2native-ref -O0`) and run, and the optimized one
  must exit the same way and print the same output (`make test` sets
  `CPPGM_LOWIR_BEHAVIOR_APP`).  An entry without parameters runs as
  written.  Otherwise a generated driver is the entry: it calls a
  parameterized entry with fixed scalar arguments or, when the fixture has
  no entry, every function of external binding whose parameters and result
  are scalars, and returns the sum of their results.  A helper the fixture
  declares and nothing defines gets a generated provider that returns zero,
  and when its declaration allows unwinding both programs also run with a
  provider that throws, so the handlers run too.  An `x.driver.lowir` beside
  a fixture replaces the generated driver and providers: it is appended as
  written, its `@main` is the entry, and the fixture's own `@main` is renamed
  `@__behavior_entry`. Use a driver sidecar to choose terminating inputs and
  check meaningful results when the default arguments are unsuitable.
  The lane's summary line says how many inputs ran,
  how, and why the others did not (a pointer parameter or result, a helper
  no provider can define, a program that does not finish); an input the
  reference backend cannot build fails the lane.

An `x.ref.expect` sidecar has two kinds of line.  Outcome lines state what
the fixture is about in terms of the LowIR it reads and writes:
`none(call @callee) in @caller` for a call that must be inlined,
`count(load) <= 1 in ^body` for a load that must be hoisted,
`none(phi) in ^merge` for a choice that must collapse.

Budget lines set upper limits. Use `functions <= N` for the number of
definitions, `instructions <= N` for the number of instructions or
`blocks <= N` for the number of blocks. A budget can also limit a
particular operation with `count(call)`, `count(load)`, `count(store)` or
`count(phi)`, or apply to one function with `instructions <= N in @function`.
Each sidecar states the required bounds and outcomes. The adjacent `x.ref`
shows one solution. You can choose a different instruction sequence.

A fixture's header comment names the outcome its sidecar asks for. A
function that the header calls a control is checked by execution and by
upper bounds only.

An outcome line without a scope counts the whole file. `none(phi)` there
means that every merge of values in every function is gone: a two-way merge
of pure values became a `select`
(`tests/o1/500-form-select-with-effect-guard.t`), or the merge block was
duplicated into its predecessors.

A line scoped to a block (`in @f ^body`) counts the block of that name in
your output. When a pass duplicates or unrolls a block, give the copies new
names and leave the original name on the block that still runs one pass at a
time.

The adjacent array update fixture exercises reuse between iterations. If
the loop writes either element, use the value the next iteration would
actually load. Check reads and writes through other pointers before reusing
a value, and keep the initial load on the path that enters the loop. Try
the positive, zero-trip and aliasing cases with `make check`.

A scope names a function by its LowIR name. Most driver-lane sidecars name
`extern "C"` functions. The others name a C++ function that is not
overloaded, as the supplied references spell it; `../pa8/lowir.md` does not
fix that spelling, so with a front end that spells the name differently the
bound has no effect.

Some sidecars hold only a loose envelope that the unoptimized input already
meets (`600-uniform-local-fill`, `500-conditional-vector-reductions`,
`500-lane-planning`, `600-packed-loop-invariants`). They check behavior and
guard against growth; no transformation is required.

A source fixture in a driver lane is also run: the emitted LowIR is built
into a program through the object path and compared with the source built
at the lane's level (`CPPGM_BEHAVIOR_CHECK_APP`, set by `make test`); both
must print the same output and exit the same way.  A source that does not
build at that level is skipped.

To evaluate one sidecar by hand:

```sh
$ perl ../scripts/expect_ir.pl tests/o1/x.my tests/o1/x.ref.expect
```

`make test-kernels` adds six dynamic work checks: bounded search, aliased and
disjoint field updates, narrow arithmetic, state crossing a cold call and
conditionally updated floating state, plus adjacent updates with an invariant
factor.
They use one host-built scalar oracle and driver, and compare startup-subtracted
Cachegrind instruction counts against the host GCC run at the level in the
`.quality` file (`-std=c++11 -O<level> -g0 -fno-lto`). Each `.quality` file
publishes its limit; the supplied frontend and unoptimized backend isolate
your LowIR work. A scalar solution meets every limit: no kernel needs vector
instructions. The ordinary course suite includes these checks. See
[improvements.md](improvements.md) for their edge cases and measurement method.

Library-call rewrites must preserve side effects and use an ABI provided by
the target runtime. Keeping independent calls is valid; tests judge behavior
and linkability rather than requiring a combined helper call.

#### Fixture families

The paragraphs below say what groups of course fixtures require. The exact
bounds are in each fixture's sidecar.

The `tests/driver` fixtures use facts that the C++ lowering of earlier
assignments states (`../pa8/lowir.md`, "Facts The C++ Lowering States").
`alias=exclusive_result` on a result parameter (PA12): a store into the
result's first `object_bytes` bytes changes nothing that another name can
read, so loads and `repeatable` calls on other storage stay valid, and field
copies into the result can combine. `repeatable=yes` (PA28): an equal call
may be reused while the memory it reads is unchanged. `return=nonnull` and
`noalias_result=yes` (PA28): a null test of the result is constant, and a
store through the result leaves earlier loads valid. `object_bytes=N` with
`N` greater than zero ("Instruction Facts"): the pointer is not null, and
`copy nonnull` keeps that fact after inlining. If your `tests/driver/o0`
output lacks one of these facts, the fixtures that use it fail for that
reason.

In `600-signed-divisibility`, test whether a signed value is divisible by
a power of two using its low bits. This works even for negative values.
Keep the signed remainder when another use needs its value, as in `shared`.

In `600-bitwise-complements`, each bit is set in exactly one of `x` and
`~x`. Use that fact for AND, OR and XOR. In `keep` the two operands
come from different inputs.

In `600-next-multiple`, replace the search for the next multiple of a
power of two with arithmetic. The loop increments at least once, even
when its input is already aligned. Preserve unsigned wraparound, the
value just before the last increment and every volatile access in
`observed`.

In `600-aligned-add`, the first advance clears the low three bits.
Combine the two advances in `twice`. When values arrive from several
paths, prove that the bits are clear on every path before relying on it.

In `600-signed-dot-product`, keep the vector loop short. One approach uses
`pmaddwd` to multiply pairs of sign-extended bytes and add the products
into 32-bit lanes. Count the initial sum once.
Check lengths just below and above eight elements and leave both pointers
untouched when the length is zero.

An object of at most 16 bytes whose eightbytes are all INTEGER may cross a
function boundary as one integer value: `i64` up to 8 bytes, `i128` from 9
to 16 bytes (`../pa8/lowir.md`, "Object ABI Conventions").
`400-scalar-aggregate-copies` allows no `copyobj` and
`500-packed-floating-bits` allows no store in `@floats`; this form reaches
both. `600-source-returned-object-copy` accepts this form or one `copyobj`.
Returning a staged object must preserve any stores to it after the copy.
Use both objects' access facts before forwarding the return to the source.

No course fixture requires a particular admission cap or pass order. The
fixtures about inlining state outcomes that a range of policies reach. A
small leaf goes inline on an ordinary path, and a single-use internal
function goes into its caller. A callee is measured after it is simplified:
the inline fixtures with long runs of identical stores are not size tests,
because the stores are removable. A callee that has grown by inlining is
judged at its current size (`500-final-callee-inline-cost` bounds the
caller). Straight steps of an unrolled loop may count as one, because they
merge with what the caller knows. Steps with branches of their own stay as they
are: do not copy eight of them to each of the six callers in
`771-unrolled-steps-with-branches`. A large `binding=weak` helper is shared
with other translation units, and `400-weak-worker-growth` bounds its caller.
An upper bound on a function removed by optimization still holds.

A call of a `cold=yes` function marks its block as rare, like a block that
reaches a `return=noreturn` call; a `likely` or `unlikely` prediction marks
one target of its branch as rare. A call on a rare path may stay a call or
go inline: the bounds of `400-cold-call-sites` and
`500-predicted-cold-call-inlining` leave room for one copy of each callee.
An ordinary caller still inlines a small callee.

Rare does not mean never. A vector grows on a path that calls a cold function,
and a parser that builds many short strings takes this path for each of them. A
call there makes the caller put aside all that it holds in registers. At O3, let
a leaf of a few instructions without a loop go inline on a rare path too
(`851-a-leaf-on-a-rare-path` under `tests/regression/o3`), but not one that calls
something else (`checked`) or loops (`digits`).

A `select` or `switch` whose condition is a join of constants is already
decided on each incoming edge. The tagged-value fixtures
(`500-constant-phi-*`, `500-optional-payload-select`) expect the tag, the
dispatch and the storage the tag guarded to disappear. Volatile reads, an
edge where the tag is not a constant and values computed after the join keep
their place. Take each constant at the tag's width before testing it.

A switch whose arms only return constants, or one base address plus constant
offsets, can read its result from read-only data after one range test (see
"Result tables for switches" in the [design notes](design-notes.md)). A
short chain of selects meets the same bounds of `400-return-switch-tables`.
Add no data read where every case returns one value, and keep a default
path's effects.

The sparse-dispatch fixture (`500-sparse-full-key-dispatch`) bounds the
size of `dispatch`. An ordinary switch, a bounded comparison tree and a
guarded table are all valid. If you use part of the key to index a table,
prove the index is in bounds and confirm the entire key before taking a
case. The test includes misses that have the same low bits as real cases.

The repeated-query fixture (`500-share-query-miss-path`) gives several
calls the same inputs except for the tested key. Test the common key on
entry without a predicate call. A proven miss can skip the entire chain.
On a possible match, keep callbacks and exceptions in their original
order. A short comparison chain and a membership test both fit the
published bounds. Only share reads whose values and effects can be proved.

The O3 bit-recurrence fixtures bound repeated shift/XOR work across several
word widths and constants. `k` steps with one constant are linear over bits
(see "Library math and representation" in the design notes): the result is
`x >> k` combined by XOR with a function of the low `k` bits alone, and that
function fits in read-only data indexed by those bits. The size bounds leave
room for one table or for two smaller ones; a form that still spends four
instructions on each step does not fit. The bounds are static instruction
counts: in `500-source-bit-recurrences` a table read meets them, and so do a
loop left rolled and the four unrolled steps of `update_nibble`; eight
unrolled steps for each byte of `update_word` do not. The behavior drivers
exercise every byte input, wider seeds and cases that invalidate a shortcut.

An object returned by value is a read of its storage, not an escape of its
address. Preserve actual address captures, pointer returns, volatile reads
and physical frame observations when combining field copies.

In `610-read-only-pointer`, two fields are read through a private pointer.
At O3, pass the field values directly and remove the caller's temporary
stores. At O0, preserve the original pointer call. See
`610-private-pointer-controls` for cases involving writes, escaping pointers,
aliases, recursion, indirect calls, volatile loads and conditional reads.
Keep their observable memory behavior. In `conditional`, read each word
only on the branch that needs it.

In `610-aggregate-field-limit`, only the two ends of a 64-word copy are
read. Extract those words without copying the whole object. Keep the
larger control compact. In `610-unrolled-byte-copy`, use one load for
`read_word` and preserve the individual volatile reads in `observe`.

In `620-byte-mask`, each lane of `0 > byte` has the sign bit of the
original signed byte. Use a single vector operation and one load in
`signs`. The same shortcut would mishandle zero in `less_than_one`.
Preserve the volatile load in `observed`. In `both`, the caller reads
the comparison lanes too. The first input byte is 128, so its output
lane must be 255.

In `620-cold-result`, `grow` reads a checked result from a local slot.
At O3, eliminate the call to `pair` and the loads and stores in `grow`.
Keep the two calls to `grow` in `main`. The control marks the helper
`cold_pair` itself cold. Keep that call in `slow`. The executable checks
both ordinary and overflowing inputs.

In `621-byte-chain`, read the four adjacent bytes in `word` with one
load. The pointer can have byte alignment and the high bit of the result
can be set. Keep the volatile access in `observe` and read the original
first byte in `overwrite` before replacing it. In `low_byte` only the low
byte survives a merge. Return it without any conversions.

In `621-short-record`, eliminate the local loads and stores in `layout`.
Both paths initialize exactly six bytes. The last two bytes can arrive
as one halfword or as two separate stores. The control `cross` writes a
halfword at offset three. Its high byte must reach the result.

In `622-tagged-cursor`, remove the repeated tag check in `read`. A bad
byte still advances the cursor. In `packed`, the input path always carries
a byte, but the fallback can carry a byte or a full error code. Eliminate
the pointer phi and keep the fallback test. Keep both functions free of
stores. Each call supplies a null pointer for the path it skips.

In `622-interior-bound`, unroll `scan` through its third byte. Every trip
that continues must have passed the limit check. Eliminate that comparison
and the pointer phi. Preserve the length check before each read and the
number of bytes consumed on each exit. In `skip`, a low byte can bypass
the limit check. The sample skips it on the third byte and reads all five.

In `813-three-rounds-that-branch` (`tests/regression/o3`), a processor cannot
tell the last round of `three` from the others, because each round takes its own
way through several branches and calls. Three copies need no counter. Find the
counter although five ways lead back to its test and two enter the loop, as long
as all of these bring the same value. Do this for very few rounds only.

In `623-small-snapshots`, `advance` reads the two words of a slice and
`fields` reads a byte and a halfword from a six-byte record. At O3, pass
the fields directly and remove the input stores in `tail` and `small`.
Preserve the empty slice and read only the initialized fields. Keep
the pointer parameter of `public_byte` and the calls to `mixed` with
both local and nonlocal storage. At O0 keep the original calls.

In `624-forwarded-effect`, `relay` forwards a tag to `leaf`, which
ignores it. At O2, remove the tag from both private calls. Preserve
the effects of evaluating the argument. Running `repeat(2)` must call
`tick` three times and return 15.

In `748-an-argument-through-three-calls`, `low` ignores a product and a
pointer to a local copy of it. `middle` computes both from two arguments
that nothing else reads, and `high` and `top` compute those. At O2, pass
one number at each private call. Remove the slot, its store and all of
the arithmetic that only led to a removed argument. Keep both
parameters of `top`, which other files may call.

In `624-private-arguments`, `relay` appears before `leaf`. At O3, keep
both calls to `relay` and its call to `leaf`. Pass only the two live
words at each call. Once the common mode selects the fast arm and the
unused argument of `leaf` is gone, `relay` has no use for its bias.
Remove the branch, the XOR and the temporary records. Preserve the
order of the words in each call and the wrapping subtraction. At O0
keep the original calls.

A target with more argument registers gains as much from this
(`826-arm-two-words-behind-a-pointer`, `tests/regression/o3`). Leave a pass out for
a target only if you measured that it costs there: most of these were first written
for x86-64, and Arm64 needs nearly all of them.

In `625-tagged-payload`, `decode` tests the high bit, strips it and
adds one. The remaining 31 bits cannot overflow a 32-bit word when
incremented. At O3 use integer operations without branches or selects
in `decode`, `wide` and `forced`. In `forced`, bit 1 guarantees that
the input to the subtraction is at least two. Keep the zero case in
`wrap`, where the larger bias can wrap, and take the tag and payload
from their respective words in `separate`.

In `626-nested-fields`, three paths supply words through two joins.
Only the second byte of the selected word reaches the result. At O3
let `field` read the byte directly on each path. In `observed`, keep
the volatile 32-bit access on the second path at its original width.
Avoid reads on paths that the input did not take.

In `627-word-accumulator`, each iteration copies eight bytes into a
private word and adds it to a running sum. At O3, eliminate the byte
loads and stores in `accumulate` and use packed 64-bit addition for
disjoint ranges. Preserve carries across bit 31 and count the initial
sum once. If the state overlaps the input, later iterations must see
earlier writes. A zero count allows null pointers. In `replace`, return
the word copied before the write and leave the new value in memory.

In `628-result-fields`, the private function `produce` fills the last
two words of a local record. At O3 keep both calls in `record` and pass
the two words that `sum` reads by value. Check whether the writer can
expose the result address. The `exclusive_result` promise alone allows
`publish` to save the pointer. Keep the load in `read_saved` and observe
the update through the saved pointer.

In `629-array-copy`, a loop saves its cursor before copying a byte
and reloads it after the write. Prove that the output cannot change
the cursor or any unread bytes. At O3 use one four-byte store for
`append` and one eight-byte store for `indirect`. Return the offset
just past the last byte, including for unaligned output. In `slide`
each write supplies the next byte to read. In `emit` preserve the
four volatile byte writes in order.

In `630-result-overwrite`, a producer fills a temporary and the caller
writes 9 to the output before copying the temporary over it. At O2 the
output must still contain the value from the producer.

In `630-result-copies`, a private function writes a complete 20-byte
result. At O3 have `wrap` pass its output buffer directly to the
producer, even when the last word travels separately. In `tagged`
keep the tag store and write the payload just past it. In `local`
write the two results into separate fields of one record. Check that
moving a write cannot change the program. In `overlap` and `replace`
the payload must win over a prefix write, including when it starts at
offset zero. In `observed` the volatile read must see the old value.
In `escaped` a later write through the saved address
must leave the output alone. In `partial` one return path leaves the
first word untouched, so its initial value must survive.

In `631-packed-comparisons`, `equal` checks two bytes and the remaining
48 bits of each word. At O3 read each word once and compare the pair
once. In `different`, either half differing leads to the same exit.
Combine the tests without branches in both functions. Do the same for
`gap` and `low40`, taking care to compare only the selected bits.
In `sign`, the tested bit in each arithmetic shift is a copy of the
sign bit. Combine this test with the low byte comparison too.

Check what each path contributes to the result. In `score` the first
mismatch determines the score. In `retained` the same predicate is
false on one incoming edge and true on another. In `guarded` a mismatch
on the first byte must skip the volatile store.

In `632-boolean-ranges`, `name` recognizes digits, letters and underscore.
At O2 and O3 use at most three comparisons and no branches or selects.
Look for two equal-length ranges where setting one bit maps every
element of one range to the corresponding element of the other.
In `cross` only the starts have this property. Check all 256 byte
values to see why the same rewrite would be wrong there.

The two ranges can also be tested by two branches, as in
`784-letters-of-either-case` (`tests/regression/o3`). In `word` the second branch
asks for a digit as well: test both letter ranges first, and leave only the digit
to the second block. That block then runs less often, so it may only compute
values. In `counted` it stores something, and the tests stay.

Use one comparison for the signed interval in `window`, including
when the input is the smallest or largest signed integer. In `wide`
the select tests whether the whole condition is nonzero. Even the
value 2 must produce true.

In `634-copies-of-one-constant`, a slot holds a copy of a read-only table
and is only read. Read the table itself and drop the copy. The table's name
can reach the copy through a temporary. Several copies may fill one slot if
they all copy the same table, which is what each use of a Rust `const` array
in a loop looks like. Keep the copy if the slot can hold anything else: in
`either` a second table, in `stored` a changed word, in `passed` what a
callee writes and in `written` an older value of a global that changes.

In `635-floats-of-one-word`, a structure of floats was passed by value and
inlined, which leaves one integer load, a shift and a conversion per float.
Load each float by itself: that saves the shifts and the moves between
integer and float registers. Do it only when all uses of the word are such
floats and nothing writes to memory before the last. Otherwise the word stays
in a register anyway, and the program would read the same bytes twice.

In `633-result-paths`, the short path through `make` writes two trailing
zeros. At O3 let the native generator see those constant stores together
by avoiding a separate phi for every field. Both branches must still
write the complete result. The incoming edges are listed in different
orders in the phis.

In `read` load at most the tag and the common word before branching.
Only one arm needs the last two words. If you delay those reads, they
must still see the values from the call before the volatile overwrite.
In `again` the second call replaces the result before the branch, so
the first result's fields must be read before that call.

In `634-record-reads`, the index in `pick` is known only at run time.
At O3 read the selected word directly from the argument and keep
the update to that argument. The temporary copies have no other use.
In `tail` wait until both branches select the full record before
reading the last word. The volatile overwrite must follow that read.

In `repeat` each iteration writes the source word that the next
iteration would read. That read must still return the saved value.
Check every path between the copy and its uses, including backedges.

In `635-branch-fields`, the same word is used whole on one arm of
`pick` and as two fields on another. At O3 avoid reading it on entry
and extract the flag and the upper half without shifting a full word.
In `saved` the middle block overwrites the record. The later read
must still see the original upper half. Check the entire path when
moving a load across more than one branch.
In `shared`, both arms use the same byte. The overwrite in the entry
block forces the read to stay before the branch. Read the byte once
and use its value on either arm.

In `636-packed-fields`, consider the result of each comparison for
both possible tags, even when the tag itself is unknown. At O3 only
the input comparison in `choose` is needed. Check the predicate and
width carefully. The two arms of `negative` have different signs.

In `rank` and `flag`, recover the original scalar when the extracted
bits all came from one input. Track the position of those bits across
shifts and extensions. In `overlap`, a second input can set bits in
the same byte. The result must include both inputs.

In `637-tag-edges`, the tag occupies the low byte of a word.
At O3, use the three input decisions in `route` to reach the
correct arm. Each arm can still receive two different payloads.
In `outer`, both the sum and the difference leave the low byte
clear. Avoid packing those results just to test the tag. In
`separate` each arm has its own payload and can return directly.

In `live`, a shift by seven puts a variable bit in the tag. Test
both odd and even inputs. Preserve the volatile store selected by
the branch and the original word used after the paths meet.

In `638-scalar-snapshot`, `decode` returns a flag or an error code.
Its error arm copies one byte and immediately reads it. At O3,
avoid leaving any copies, loads or stores in `decode`. Preserve the
saved value in `snapshot` when the source changes. In `part`, a
one-byte read leaves a second byte for a later volatile load.

In `639-order-comparisons`, subtract two strict integer comparison
results to encode less, equal and greater as −1, 0 and 1. At O3
`missing` can return false directly. Both `edition` and `earlier`
can test the original operands with one comparison. Account for
the width and signedness of the outer test. Preserve the stored
tag in `save`. In `mixed` the signedness differs, and in `other`
the two comparisons use different operands.

In `640-shifted-fields`, consider which bits the final truncation
keeps. At O3, `word` can read its low 32 bits directly and `byte`
needs only the left shift for the volatile store. Keep the sign
fill in `signed`, where the result is wider than the surviving
field. In `second` the two shift counts differ.

In `641-record-iteration`, the row index is only known at run time.
In `visit`, both endpoints use the same row. At O3, remove the loop
and its pointer comparisons while preserving the three conditional
increments in order. In `span`, the endpoints use independent indices.
The example visits seven bytes there. Preserve every volatile read.

In `642-spare-capacity`, a subtraction or XOR used only to test for
zero can compare its operands directly at O3. In `reserve`, the first
branch already proves that the unchanged length and capacity differ.
Test the pair again only after reloading both fields. In `observed`,
the volatile read must still run when the new pair is equal.

In `643-countdown`, the entry guard in `fill` excludes a zero bound.
At O3, carry the value being stored and decrement a separate remaining
count. Both stores see the same value, including when it wraps. Keep
the unsigned test in `always`, which runs once even for a zero bound.

In `644-boolean-byte`, a one-bit store writes a byte containing zero or
one, even for a wider input. A one-bit read sees only the low bit.
In `check`, prove that both incoming values are booleans before removing
the error test at the join. In `decode`, byte 2 can still occur and must
return 99. At O3, eliminate the private memory round trips.

In `645-select-feedback`, the pointer in `count` advances identically
whether or not the count increases. Use a select for the count at O3.
In `walk`, the choice of pointer feeds the next load. Keep that branch.

In `646-leaf-calls`, simplify `isolated` even though it has no calls or
callers. The only use of `bump` takes its address. At O3, fold the known
callback in `main` and keep the indirect call in the public `dispatch`.

In `647-recursive-no-inline`, the promise on `fib` also applies to calls
from `fib` itself. Keep the error path through the cold `report` function.
A tail call may become a loop. Avoid copying the recursive tree at O3.

In `648-impossible-tag`, the missing layout in `recover` can only reach
two unreachable exits. At O3, remove the tests and compute the result
from the successful payloads. In `checked`, a missing layout has a real
return value. Preserve the overflow and size checks there.

In `649-record-stride`, the callback receives a private copy of a
16-byte record. At O3, load and store the two adjacent words together
and carry the byte offset through the loop. Prove that the final
increment fits before scaling the exit bound. In `wrap`, the offsets
repeat after four iterations. Include all six in the sum. The caller of `slide`
passes overlapping ranges. Preserve the order of its reads and writes.

In `650-conditional-copy`, `choose` reads just the tag and a few fields
when it skips the callback. At O3, read those fields directly and make
the private copy only on the call path. The callback may change its
argument. In `observe`, it saves the address on the first iteration.
The final load through that address must see the second record even
though the second iteration skips the call.

In `651-partition`, `search` probes the midpoint of a nonempty sorted
slice. Each iteration chooses a base and removes half the remaining
length. At O3, use a select for the base so the only branch in the
loop tests the remaining length. In `walk`, the next load also depends
on the previous result, but the step stays fixed. Keep that branch so
the processor can speculate through predictable updates.

In `652-order-guards`, `order` encodes the results of two strict
comparisons. At O3, remove the redundant equality test and the branches
that guard the greater-than result. If the arguments are equal or in
ascending order, the greater-than result is already false. Check both
outcomes of `mixed`. A signed and an unsigned test on the same bits can
both be true.

In `653-load-schedule`, `gap` has an independent load between a
read and the addition that consumes it. The O3 reference schedules
the addition next to its input. In `observe`, keep both volatile
accesses in order and compute the answer from the original value.
A straight-line function with no value that can move earlier can
skip building the integer scheduling tables entirely.

In `654-vector-payload`, a tag determines whether the caller needs
a pair of fields. At O3, read the vector only on the copy arm of
`forward`. Read it before the volatile overwrite so both original
words reach the output. In `snapshot` the overwrite comes before
the branch, so keep the load before the overwrite.

In `655-return-store`, both arms of `classify` write a volatile byte
and return. At O3 select the byte and return value using the same
comparison and issue the write once. In `separate`, only the chosen
address may be written.

In `656-slot-cost`, the caller fills a local record and passes its
address to a hash function. At O3, compute the hash in `local` using
the original inputs without writing and reloading the record. In
`borrowed`, the record belongs to the caller of that function.

In `657-inline-tags`, the tag in `small` can be either 2 or 5. Both
choose the same arm of `dispatch`. At O3 remove the call and branch
while writing the actual tag once. In `mixed`, tag 6 takes the other arm.

In `658-cold-caller`, inline the ordinary helper inside `cold_caller`
at O3. Keep the calls to `step` in order. The call from `ordinary`
to the explicitly cold `rare` should stay out of line.

In `659-single-use`, the expanded `round` is large, but private.
At O3, move its work into `run`, its only caller. Preserve every
step in the sequence.

In `812-a-cleanup-with-one-caller` (`tests/regression/o3`), `straight` is long,
private and has a cleanup. It has one caller, so moving it there copies nothing.
A processor remembers where the last few calls return to, often 16 of them; in a
program that nests its calls deeper, every return from further out is predicted
wrongly. Do this last, when no caller is copied any more. Leave `rounds` where
it is: next to the work of its loop a call takes no time, and what is known about
its parameters would be lost.

In `817-called-once-but-copied` (`tests/regression/o2`), one call names `rebuild`,
but the function around it is `force_inline` and has three callers. Moving
`rebuild` there makes three copies of a long body, and a program with hundreds of
map types gets hundreds. Leave the call in `make_room`, so that its callers share
`rebuild`. `set_up` has one caller, so `prepare` can still move along.

In `660-narrow-load`, forward narrower integer loads from wider known
loads, stored literals and private slots without emitting duplicate
offset-zero loads. In `escaped_high`, keep the upper load while the
passed slot must stay in memory.

In `661-ptr-copy-null`, retype pointer-width integer equality compares
through pointer copies to pointer compares at O3 so null selects and
in-bounds address offsets fold directly. Keep `non_zero` intact.

In `662-packed-phi`, split packed integer phis whose uses only extract
bit slices, including cascading byte-packed joins in `byte_stages`, so
constant tags and packing shifts disappear at O3. Keep `escape_packed`
intact when the whole packed word escapes.

In `663-branch-chains`, collapse unordered contiguous branch chains in
`unordered_range` to one range test and sparse three-way chains in
`sparse_mask` (including a pure fallthrough step block) to a range
guard plus bitmask test at O3. Keep `distinct_phis` separate when the
shared target has differing phi values.

In `664-sink-diamond-loads`, sink local-slot vector loads in
`sink_past_diamond` out of the entry block into the single-predecessor
error arm even when the error arm contains a cleanup diamond before its
final use. Keep the load in `keep_multi_pred` before the multi-pred join.

In `665-slice-index-step`, place constant-offset pointer index steps
after local reads through pointer copies in `sink_slice_step` while
leaving `keep_live_base` unchanged when the base pointer stays live out.

In `666-pair-compare-threading`, thread duplicate variable-to-variable
comparisons in `thread_vec_push`, fold dominating pair comparisons in
`dom_pair_fold`, merge redundant same-pair `or` comparisons in
`merge_or_cmp`, and cancel byte-index pointer-copy differences in
`sub_index_diff`. Keep `cross_sign_guard` intact across signed and
unsigned domains.

In `667-bit-bounds-and-ctz`, fold masked-index bounds checks, `ctz`
range bounds and nonzero `ctz` sentinel `or` masks in `hash_ctz_bounds`,
and non-wrapping zero-extended `u32` addition overflow tests in
`u32_add_no_wrap`. Keep the sentinel `or` in `zero_ctz_guard` when the
input may be zero.

In `668-cross-block-vector-load`, forward cross-block `v128` loads through
a vector `phi` in `forward_vec` and partially forward across the clobbered
arm in `clobbered_vec` while keeping the volatile load in `volatile_vec`.

In `669-overwritten-bulk-stores`, remove `zeroinit` fully covered by
subsequent stores in `overwrite_zero`, drop scalar stores overwritten by
non-aliasing `copyobj` in `overwrite_by_copy`, and fold init-less unrolled
byte copies in `initless_byte_copy`. Keep the store in `copy_reads_first`
when the following `copyobj` reads from that address.

In `670-udiv-bounds-and-ptr-diff`, fold unsigned division bounds on `ctz`
in `ctz_udiv_bounds`, remainder-times-constant bounds in `umod_mul_bounds`,
and byte-index pointer-copy differences in `ptr_index_diff`. Keep the
unbounded signed division guard in `signed_div_guard`.

In `671-wide-epilogue-and-licm`, avoid re-vectorizing or unrolling the
scalar epilogue of a wide loop in `epilogue_no_revect` and keep cheap
extracts inside non-latch-dominating rare loop blocks in `rare_extract_licm`
while still hoisting latch-dominating extracts in `hot_extract_licm`.

A loop over arrays often tests each index, and a failed test ends it. In
`857-tests-that-fail-late` (`tests/regression/o3`), `blend` has four ways out. Each
test compares a number that goes up by one with a limit that stays, or asks the same
in every round. So compute before the loop how many rounds pass each test: the limit
less the first number, and none if the first round fails. The least of these counts
is the number of rounds in which the loop needs no tests and can run in lanes. Let
the loop itself go on from there, with its tests. It then fails in the same round and
with the same index as before, after the same stores. It can go on after any round,
so the rounds that are left over when the lanes are full need no loop of their own.

Count whole rounds, from the header back to the header, and each exit is the same to
you, whichever test ends the loop normally. The sum of an index and an offset can wrap
(`moved` with an offset of -1): compare the first number without the sign, and count up
from it. Make no copy of the loop if it cannot run in lanes (`running`).

The greatest of many numbers is the greatest of the greatest in each lane, so a loop
that keeps it can run in lanes (`858-the-greatest-of-all` in `tests/regression/o3`).
Begin every lane with the number from before the loop. The x86-64 baseline has
`pmaxub` and `pminub` for unsigned bytes, `pmaxsw` and `pminsw` for signed numbers of
16 bits, and no others. Turn the highest bit of each lane over, and the order of
unsigned numbers becomes that of signed ones and the other way around. A loop that
keeps such a number can keep it turned over, and turn it back behind the loop. For 32
bits `pcmpgtd` compares signed numbers, and its mask chooses each lane. The comparison
must have no reader but the choice: `place` keeps the index of the greatest number with
it, and `running` stores the greatest number of each round. Leave both alone.

A wide loop whose round is one load and one addition spends its time on the test and on
waiting for the sum. In `859-new-values-before-the-sum` put two or four rounds behind
one test, and add the new registers to each other before you add to the sum: additions,
`and`, `or`, `xor` and the extremes give the same result in any order, those of `float`
do not. Each turn then waits for the sum once. The limit of a wide loop is the last
number with which a round may begin. So count the rounds up to the limit and one step
more, which cannot be past the end of the array.

In `672-constant-and-versioned-fills`, collapse repeated-byte constant
wide-fill loops together with their scalar tail into a guarded `memset`
in `const_fill_collapse` and `const_fill_cloned_literals`, version runtime
wide-fill loops through simplified entry guards without vectorizing their
`< 16`-byte scalar tail in `runtime_fill_versioned`, and keep
non-repeated-byte constants in `non_repeated_const_fill` and volatile
stores in `volatile_fill_kept` out of `memset`.

In `673-copy-loop-dst-bound`, recognize destination-bounded pointer copy
loops for both integer (`copy_dst_bound_u32`) and floating-point
(`copy_dst_bound_f64`) elements with an overlap guard while keeping
volatile copies intact in `volatile_copy_dst_bound`.

In `674-wide-aggregate-slots-and-inline`, split 8-byte aligned `i128`
accesses on private aggregate slots so wide register-pair slice helpers
(`slice_pair_inline`, `select_wide_inline`) promote and inline cleanly,
fold split-and-repacked `i128` round trips in `repack_passthrough`, and
keep volatile `i128` slot accesses intact in `volatile_wide_kept`.

In `789-fields-written-as-one-number` (`tests/regression/o2`), an object of
twelve bytes comes back from a call in one `i128`, and the store covers the
copy of its fields. Once the `i128` is two halves, look at the slot again: it
has a store for each half now, and the copy ends in the middle of the second.

Do not wait that long where only the slot is in the way. In
`791-a-pair-with-a-short-copy` (`tests/regression/o2`), an `i128` is stored in a
slot, a byte of it is tested, and a copy takes twelve bytes. No field can end
where the copy ends as long as one access covers all sixteen. Before the slot is
split, load and store each half of such an `i128` by itself, constants included;
an `i128` that no copy cuts can stay whole. When this comes only after inlining
and the scalar rounds, a slot in a loop keeps the bytes of the round before
beside a new tag, and the loop carries them (`sum`).

A product of two `i128` consists of products of words as well
(`855-a-product-of-two-pairs` in `tests/regression/o3`). Both halves of the
product of the low words count, and for the high word of the result also the low
halves of the two products of a low and a high word. Only the first one stays an
`i128`, with two extended words, and back ends have an instruction for it.
Extend with the sign if both factors were extended that way: then nothing has to
be added. Where the high word of a factor is zero, a product falls away.

A default value has the same effect. In `793-a-default-in-wide-pieces`
(`tests/regression/o2`), one path copies an object out of an option and the
other writes its default with stores of eight bytes, which begin between the
fields. The slot is read by its fields. Such a word is never what a register
carries through a call, so load and store its halves one by one (`given`), and
the copies then move the fields that are used. A constant can be cut wherever it
is stored.

An object whose alignment is four can also move by four bytes. In
`852-an-object-behind-a-tag` (`tests/regression/o3`), `scatter` puts an object
together and copies it into an option, behind a tag of four bytes. What was an
eightbyte of the object now begins in the middle of one of the option's, so no
field of eight bytes exists on both sides, though every half does. Give both
slots a field for each half that such a copy moves, also where nothing but
copies reads or writes it. Limit this to small objects (64 bytes are enough),
since a large one is cheaper to move whole, and to objects that no call fills.
What a call writes, and each copy of that, is best written where it goes
(`827-wasm-result-staging-and-nrvo`). Two loads or stores that end up side by
side can become one again.

An object that is put together and copied to where it goes needs no memory, but
a cleanup that destroys it takes its address. In
`854-an-object-for-the-way-out` (`tests/regression/o3`), give the cleanup an
object of its own, copied where the cleanup begins (`hand_on`). The first object
then has stores and copies only, and its values can go straight to their place.
Otherwise the copy reads in large pieces what was just stored in small ones, and
a processor has to wait for all of them. The cleanup of an inlined function can
go on to the one of its caller (`through`). The copy is right there as long as
nothing on the way has used the object, but not after a cleanup that wrote to it
(`changed`). If an index that varies led to an address before the exception, the
offset in the new object is not a constant either (`indexed`): leave such an
object as it is.

In `675-slot-sharing-cold-traps-and-wide-literals`, propagate `cold=yes`
across wrappers of cold callees (`cold_wrapper`) without marking warm
callers (`warm_caller`), merge duplicate cold `abort()` tail blocks
(`merge_abort_tails`), share non-escaping stack slots across unkept and
builtin `memset` calls (`share_nonescaping_slots`) while keeping
overlapping (`keep_overlapping_slots`) and escaped (`keep_escaped_slots`)
slots distinct, hoist repeated 64-bit x86-64 loop literals
(`wide_loop_literals`), and combine adjacent 32-bit loads compared against
halves of a 64-bit word (`join_load_word_compare`).

Blocks that merge have to agree in everything that an instruction does. In
`762-one-store-in-two-orders`, two paths end in the same atomic operation in two
memory orders. A merged block would have one of them and could lose the order
that the other threads rely on, so keep both (`announce`, `look`, `count`).
Paths that also agree in the order still merge (`same`).

A store that only one way behind a branch reads can move to that way. Before it
passes an atomic operation, a fence, assembly or a call, find out whether these can
reach the slot. In `860-an-atomic-through-a-pointer` (`tests/regression/o2`), the
address of the local was given away, and each atomic operation gets to the local
through a pointer. The store has to stay in front of it, although no instruction in
between names the slot.

In `861-a-store-for-the-last-owner` (`tests/regression/o3`), the last owner of a
shared object is passed on by its address, and in a loop most rounds have no last
owner. The atomic operations and the call of `@note` have no way to the slot of
`owners`: `@end` gets its address and does not keep it. Move the store to `^last`,
for a store right before an atomic operation makes that wait. `@keep` does keep the
address, and `@look` reads the slot in the next round, so the store of
`kept_owners` stays.

In `708-a-large-slot-copied-out-whole-with-one-field-updated-stays-one-copy`,
`pick` chooses between two 256-byte objects and updates one word. Copy the
chosen object into the result once per path and update the word there.
Avoid splitting every word at the join. The control, `tally`, reads three
words and updates a fourth.

In `709-eh-moves-share-one-slot`, extend non-escaping slot sharing and move
joining across exception-handling regions (`eh_chain`, `eh_dead_after_throw`):
track active handler stacks so slots dead on both normal and unwind paths
collapse into one slot and drop their move copies, while keeping slots live in
a cleanup handler or overwritten only after a potentially throwing call apart
(`eh_handler_reads_source`, `eh_overwritten_after_throw`).

In `710-exclusive-result-named-across-calls-and-cleanup`, name a returned local
slot directly as the caller's exclusive indirect result even when unkept helper
calls operate on it or unrelated cleanups run between the move into the result
and `return` (`chain_and_deferred_drop`), while preserving copies when the slot
may escape to an unknown call (`captured_before_drop`), when a return path
leaves the result unwritten (`partial_return`), or when a post-copy
cleanup handler can still observe the slot (`post_copy_handler_read`).

In `711-equal-constants-at-a-join`, `pick` chooses one of three texts and
its length. Two of the lengths are equal but each arm spells its own 3. At
O2, compare the constants by value and choose between those two texts with
one select for the address. Only the test for the shorter text may branch.

In `712-paired-running-sums`, the wide loop adds two registers of input
on each round. At O3 on x86-64, give each addition its own running sum so
that neither waits for the other. Seed only one of them and add the two
once after the loop. Signed overflow wraps in both functions. Check the
lengths that leave a few passes to the scalar loop.

In `804-copies-in-reverse-order` (`tests/regression/o3`), one address of a loop
goes up while another goes down. A wide loop still counts up: take the lanes of
the address that goes down from the elements below it, and exchange them after a
load or before a store. In `pairs` the elements are objects of eight bytes that
the loop copies whole, and each is one lane. Test before the loop that the
ranges do not overlap, as `main` calls it with ranges that do. The sum in
`products` keeps its order. `shorts` stays scalar, because one `pshufd` cannot
reverse eight lanes.

In `805-fixed-parts-of-an-index` (`tests/regression/o2`), the index of an access
is a sum, and one part of it is the same in every round. Add that part to the
pointer before the loop, so that the counter alone is the index. Copies that
unrolling makes then differ by a constant, which an address holds for free. An
index that goes down, as in `turned`, needs a second counter. In `total` the
index counts bytes, and for a negative `%a` the new pointer lies before the
object: it must not promise to stay inside. Leave a sum alone that something
else reads, as in `within`, and an access that only some rounds reach, as in
`some`.

In `822-behind-the-next-position` (`tests/regression/o2`), a loop moves on to the
next element before the last read of the current one. Then both addresses are live,
in two registers, and each round copies one into the other. The late read can count
from the next element: 8 bytes into one of 16 is 8 before the next. If something
else needs the current address (`last_big`), nothing is gained.

In `806-one-bit-or-none` (`tests/regression/o2`), a value is one bit or zero. A
load that is [`below`](../lowir/lowir.md#instruction-facts) 2 is its own truth:
`tested` branches on it, and `flip` turns it over with one `xor`. After a mask
with one bit, a comparison with that bit asks whether the value is not zero,
which a branch tests without a constant (`has`, `lacks`). With two bits in the
mask, neither holds.

Whether an unsigned number is above the greatest signed one is a question about
its highest bit. In `856-above-the-greatest-signed-number` (`tests/regression/o3`),
ask it as a signed comparison with zero at every width (`above`, `from`), and its
opposite likewise (`upto`, `below`). That needs no constant in a register. With any
other limit the comparison stays (`near`).

In `829-one-truth-value-or-another` (`tests/regression/o2`), `a || b` chooses `a`
if it is true. With both values at hand, this is their `or`, and `a && b` is their
`and`. The question may be turned around or have another width: follow both sides
back to the comparison (`both`, `neither`). A choice from which 2 can come stays
(`more`).

In `835-the-opposite-of-a-choice` (`tests/regression/o2`), the result of a choice
between true and false is turned around. Turn both values around instead, and the
comparison can ask for the opposite (`unlike`). Where one value is computed, this
saves nothing (`perhaps`).

In `807-fields-put-together-again` (`tests/regression/o2`), `address` cuts a word
into its fields and puts them together where they were. Follow each side of the
sum down to the value it is made of, through masks, shifts and conversions, and
keep three things: the value, how far it has moved, and which of its bits are
left. Two sides with the same value and distance are one, with the bits of both.
Several operations go for one mask, but only if nothing else reads them. A sum
of parts that share a bit is no such union (`twice`), and neither are parts that
moved by different distances (`packed`) or bits that a signed shift copied
(`signed`).

In `823-parts-set-one-by-one` (`tests/regression/o2`), a struct in one number gets
its fields one after the other. Each step clears some bits and sets them again.
Look at all the steps together: one `and` and one `or` do it, and no bit of the old
number is left in `all_of_them`. A bit that two steps set has the later value. In
`read_between` the number is read halfway, so its first part has to stay.

In `809-a-sum-in-place-of-its-parts` (`tests/regression/o2`), a loop has a call,
and a value from outside takes a register that the call preserves, or a place on
the stack. A cheap operation on such values usually stays in the loop. If it is
the only reader of one of them, move it out: its result is kept instead of that
operand. Then the next operation may follow. In `the_parts_too` the operands are
needed in the loop as well.

In `810-the-cosine-of-a-constant` (`tests/regression/o2`), `sinf` and `cosf` get
a constant. Compute the result with more precision than an `f32` has, and take
the nearest `f32`. If the result is so close to the middle between two of them
that your error could decide, keep the call. Use only operations that give the
same bits on every machine that may run your compiler, not its math library. An
infinite angle is an error that the function reports.

In `713-a-value-made-before-a-merged-test`, `first_byte` tests a length for
zero and then for one. At O3, test it once. The block of the second test
also makes a pointer that the next block loads through, so keep that value
when you skip the block.

In `773-two-tests-in-each-step` (`tests/regression/o3`), each step of an
unrolled search has two tests that lead to the same place. In `first_shown`,
both values are known before the first test: combine them with `or` and test
once, in every step and not just in the first. The address that the place
receives is the same from both tests. In `first_match` the second value may only
be loaded once the first test has passed, so both tests stay.

In `714-a-field-of-a-packed-field`, a record of small fields travels in one
integer, with a smaller record inside it. At O3, read a field of the inner
record with one shift of the whole, so that in `spaces` the byte is compared
as it was loaded. In `unknown`, the bits above the inner record can be set,
so they still have to go.

In `715-tests-of-a-product`, `size` tests that `count * 24` fits in 64 bits,
through the high half of the product, and then that it is at most 2^63 - 8.
At O3, test the count instead: each limit divided by 24. The second test
then covers the first, and both leave for the same place with the same
answer, so keep only the second. In `which` the answers differ, and in
`wrapped` the product can wrap, so these tests stay as they are.

In `716-a-scaling-that-fits`, `length` finds the length of an array from its
two ends. At O3, return the count itself: `count * 24 / 24` is `count` where
the product does not wrap. `words` divides by 8 and becomes one product by 3,
and `is_empty` tests the count. In `wraps` the product carries no such fact,
and in `pairs` the shift does not divide 24, so both keep their product.

In `794-a-product-that-keeps-its-bits` (`tests/regression/o2`), the product is
[`exact`](../lowir/lowir.md#instruction-facts): it fits as an unsigned number. A
buffer with elements is then not empty in bytes either, so `release` needs one
test, and `fits` and `words` ask the count. The product in `release_wrapping`
can be zero for a count that is not. A change of the operands of a product, or a
move to where it did not run, has to drop `exact` as it drops `nowrap`.

In `816-a-size-of-32-bits` (`tests/regression/o2`), the sizes are `u32`, as they
are where an address has 32 bits. That type is unsigned, so `nowrap` says of its
products what `exact` says of those of an `i64`. A rule about sizes that asks for
`i64` finds nothing on such a target. `clamped` compares a signed product and
goes on with it: leave that test, or the clamp is no longer seen as one.

In `795-an-integer-that-says-what-it-is-less-than` (`tests/regression/o2`), a
load and a parameter say what their integer is
[`below`](../lowir/lowir.md#instruction-facts). Start the range of the value
there: `cases` and `given` then need no test, and their masks change nothing.
`tighter` keeps its test, as 3 is allowed. In `moved`, the load can leave the
loop, but the loop may never reach it, and here the memory holds 7. Drop the
limit when you move the load. Otherwise the test of the other load, which reads
the same bytes, is decided wrongly. A load that you make wider or narrower or
turn into another instruction loses its limit too.

In `717-two-counters`, `at` counts up from zero in `filled` while `left`
counts down from `count`, and the loop goes on while `left` is not zero. The
two always add up to `count`, so at O3 `at < count` needs no test in the
body. In `below` the loop's test is the other way around. Keep the test in
the other functions. In `by_two` the counters move by different steps, in
`tested_late` the first round runs before any test, and in `goes_on` the
loop continues after `left` was zero.

In `718-a-cleanup-on-the-way-out-of-a-short-loop`, `total` throws from a loop
of four passes. At O3, write out the four passes. The block that throws opens
a cleanup whose handler reads a value from that block. If you copy a block
for each pass, every value that a handler reads must still be defined on each
way to it. One block that takes the values of the failing pass through phis
is enough.

In `719-a-path-that-writes-nothing`, a slot holds a tag and a number, and
the path of the empty option writes only the tag. A slot that was not written
may hold anything. At O3, use the number of the other paths there too, if
they all write the same one and it exists on the path that writes none. The
number then needs no choice in `one_value` and `twice_the_same`. In
`two_values` the paths write different numbers, in `made_on_the_path` the
number comes from a call on one path only, and in `written_on_both` nothing
is missing.

In `720-a-word-of-two-halves`, two 32-bit numbers are passed and returned in
one 64-bit word. Keep them in two values where a loop uses them one by one:
`fold` then counts with one addition instead of taking the word apart and
joining it again in every round. `checked_steps` makes an option in each
round, and `option` returns one whose number is the same on both paths. Leave
the word whole where every round hands it on (`moved_whole`), and where a
part is smaller than a half (`smaller_piece`).

In `769-counted-owners-in-loops` (`tests/regression/o2`), `release` begins
with an atomic step. Next to that step a call takes little time, so leave the
three calls in `release_three`. In a loop, as in `release_all`, the calls add
up: give the step the cost of a few instructions there, and copy the function
if it is short. Do the same where the program asks for a copy (`take_turn`).
In a long one (`release_checked`), leave the step behind its call even in a
loop. A C++ program has hundreds of such loops, for its shared pointers.

In `768-loops-with-an-empty-barrier` (`tests/regression/o3`), a loop shows
each value to an `asm` without instructions, as a benchmark does to keep its
work. Count nothing for it when you unroll the loop, and repeat it in every
round, with the address of that round.

In `767-a-copy-that-ends-in-a-word` (`tests/regression/o2`), the result of a
call becomes a part of a larger record, 4 bytes further along. A 64-bit word of
the record holds two numbers on one path, and the last quarter of that part on
the other. In `unwrap`, the part is copied out of the record again. Take the
word apart where such a copy ends in its middle, so that the record needs no
memory. In `wrap`, the record is only handed on whole. Build it where it goes.

In `721-zero-behind-an-address`, the comparison `0 > byte` of `620-byte-mask`
finds its zero through the address of a constant. Recognize it there too, in
`signs` and in the loop of `count_signs`. The constant that `further_on`
loads lies behind the zeros, and `main` writes the global of `below_limit`.
In `792-signs-against-an-exported-zero` (`tests/regression/o2`), other modules
can name the zero as well. That it is read-only is enough in `where_seven`. In
`signs` the definition is replaceable, and another module can have other bytes.

In `722-a-large-object-on-its-way`, an object is copied into a slot, a test
follows, and the slot is copied to its last place. Where the program declares
`memmove`, one call of it does the work of both copies, for the two places
may overlap. The slot can be named by its address, or be two slots in a row.
Keep the slot where the source changes in between or where it is read again.
A small object stays with the two copies in place.

In `776-reads-of-the-original` (`tests/regression/o3`), a value is copied whole
into a slot of its own, a part of it decides what happens, and then it moves on
or other parts are read. While nothing writes the original, all of them can read
that, and the copy goes (`least`, `part`, `twice`). Do this before the slot is
split: the parts would be loaded one by one where the copy was, also those that
are needed on one way only. Look at every way from the copy to a read. The copy
stays if the original may be written on one of them, by a call or through a
pointer that may lead to it, or later in a loop with the read. In `moved` the
place that the copy is written to can overlap the original.

In `821-one-place-further-in-itself` (`tests/regression/o3`), the original and
the last place are parts of one slot. The two copies through a slot in between
cannot become one, since the ends of a `copyobj` must not overlap. That no
address of a slot gets out says nothing about a copy from the slot itself.

In `827-wasm-result-staging-and-nrvo` (`tests/regression/o3`), what `produce`
wrote goes through a second slot. One arm hands on all of it and then changes a
field. The other hands on the part with the error. As long as nothing has written
the first slot or the second one, read the first instead, also where the second
is used on both arms. When it is only written, its writes go. Then `produce` can
write the caller's result right away: on every way out, the result has its bytes
at the same places.

In `828-a-word-behind-an-index` (`tests/regression/o3`), the other arm writes the
result or reads the slot at an index between the new tag and the copy of the
rest. Follow an address back to its object also if you don't know the place in
it, and leave the copies here. If you stop on the way, it can be any object.

In `777-what-range-a-number-is-in` (`tests/regression/o3`), an index needs no
test because of what it was computed from. Keep the least and the greatest value
that a number can have beside its known bits, since neither says all: a rest of
ten is below ten (`digit`), which no bit tells. Work out both for a sum, a
difference, a product, a quotient and a shift from those of the operands. If the
result can wrap, its range is not known (`may_wrap`). Take in what the branches
on the way here say (`past_a_test`), but not for the operands of a phi. They are
from the round before (`a_round_ago`).

In `830-the-same-on-one-way` (`tests/regression/o2`), two numbers were compared, and
behind the test they are equal. One name for both finds the product in
`same_product`. The outcome of the test is known on each way, and so is every copy
of it (`asked_again`). Leave the operand of a store as it is: `copy_if` stores what
it loaded, and then one move does for both words. The bound and the counter at the
end of a loop gain nothing either.

In `833-known-behind-a-call` (`tests/regression/o2`), what is known on a way is
known in the values that this way hands to a join, too. Hand over the constant if
the way calls something, because a register that lives across a call has to be saved
(`hands_it_on`). In `not_on_both`, one of the ways can also be reached without the
test. Where very many ways meet, do not search all of them from each one.

In `785-ranges-where-paths-join` (`tests/regression/o3`), a number is bounded on
every path to a phi: it is a constant, or a branch on that way tested it. The
phi is then in the range that covers all of them. That is worth a look where a
sum with it is masked (`sum`). A test of a signed number says nothing about it as
an unsigned one (`signed`), and one path without a test is enough to know
nothing (`open`). Write `x - (x & 7)` as `x & ~7` (`whole`), whose range is
easier to see. With ranges you can also tell that a loop ends after its first
round, whatever a later one would do (`once`): take the value that the counter
starts with for the phi.

In `786-a-constant-decides-the-way` (`tests/regression/o3`), one way into a join
brings a constant that answers every test from there to the return (`add`).
Give that way a block of its own with what is left to do. As it ends in the
return, no value has to be joined afterwards, so this is simpler than threading
one test. Walk along first and count: a test without an answer (`asks_more`), a
loop (`around`) or a call ends the walk, and a long rest is not worth a copy for
one or two tests. The way may go back to the head of a loop (`swapped`). All
phis of a block take their values at the same time, so none may see what the
walk just found for another one.

In `839-a-test-that-another-branch-shares` (`tests/regression/o3`), one way into a
block already knows the answer of its test (`%n` is 8, so it is not 4), but a later
block branches on the same result. Give that branch a comparison of its own; then
the way can pass the first test by. Do this only when a way really gets past, and
only if nothing but branches reads the result. A `match` on many names is compiled
to such tests: the same length is asked for again after each name that differs.

In `840-one-field-of-a-large-view` (`tests/regression/o3`), a small function fills a
view of 45 slices, and `one_field` reads one of them. The function is too long to be
copied for its own sake. But all it does is write its result, and where that is a slot
of the caller, whatever the caller does not read disappears with the copy. Where the
result goes on to somebody else (`hand_on`), all of it is needed, so keep the call.

In `841-fields-beyond-the-64th-word` (`tests/regression/o3`), an object of 125 words
is copied, and only words near its end are used. Split objects of up to 128 words into
their fields. If you keep a set of words as the bits of a number, 64 bits are too few
for that, in every place that has such a set. In `change` the whole object goes on to
other memory. Every word has to get there, so leave a large object like that in one
piece: one copy is cheaper than a load and a store for each word.

In `842-the-end-is-at-most-4` (`tests/regression/o3`), `read` takes 4 bytes at once if
there is room, then 2, then 1. Its end is the smaller one of 4 and the room, made by a
phi. On the way that read 4 bytes, the next two tests compare 5 and 4 with the end.
With a constant on one side, a test of two values asks about one value: look at what
the branches on the way say of it, and at what it can be by the way it is made. In
`control` the end can be 6, so the second test has to stay.

Two Booleans are compared the same way. Keep them as 0 and 1 in your sets: a set of
one-bit numbers that masks `true` to 0 takes `true` for `false`. In
`844-booleans-with-a-constant-side`, `made` has `true` on the left on one way, and on
the right one of two constants. The test has to stay there.

A chain of exclusive ors is a set of terms: their order does not matter, and one that
is there twice is gone. In `843-terms-that-cancel` (`tests/regression/o3`) look through
the steps that nothing else reads. Rebuild the chain only if a pair was left out, so
that the rule comes to an end. If no term is left, the result is 0, as in `nothing`: do
not take the two zeros of `0 ^ 0` for another pair.

In `787-fields-read-before-the-branch` (`tests/regression/o2`), two records are
compared by their second number only if the first ones are equal (`less`). A
parameter with `alias=readonly` and `object_bytes` says that its bytes are
readable and stay the same, so a load of them can go ahead of the branch, and
the branch becomes a `select`. Both have to be known (`open`, `short`), and the
step to the place is no longer `inbounds`. Do this before inlining: in the
caller nothing says how much is readable (`below`). What was read may mean
nothing when the other way is taken (`truth_or_one`); only the `select` may use
it. Two negations of a truth value cancel out (`step`).

In `790-tests-of-a-joined-order` (`tests/regression/o3`), the order of two
records by two keys is one of two numbers `(a > b) - (a < b)`, and a test asks
the joined number for `-1`. Ask each input instead. An order answers with one
comparison (`below`), a constant with a truth, a truth in 8 bits with itself or
its opposite, and a choice of two constants with a test of its condition
(`mixed`). Compare right behind the definition of the input, and join the
answers. If all inputs answer alike, the test is a constant, no matter who else
reads the number: no order is 2 (`not_above`). Otherwise keep a number that
something else reads (`kept`), or of which one input is unknown (`unknown`). A
test that only a branch reads is better off with jump threading.

A new object that gets only its tag has words that were never written. In
`847-words-that-were-never-written` (`tests/regression/o3`), `take` leaves such an
object in place of the old one. Splitting the copy into words makes stores of
values that nobody has made: leave them out, also behind a second copy (`twice`).
A word that is written on some path stays (`one_path`).

In `848-a-packed-number-and-a-call`, two paths join a word that is made of a tag
and a number. One path packs it, the other has it from a call, so only the first
can say what the halves are. Cut the halves out behind the call: that costs what
it would cost after the join, and the first path packs nothing (`number`, `both`).
Do it for one such path only (`calls`), and not if the whole word is read as well
(`whole`).

In `850-bits-stored-as-they-are` (`tests/regression/o3`), the bits of a float are
stored as an integer, or the other way round. In memory the two are the same, but a
copy between them moves the value to another kind of register. Store what was
computed as what it is (`stored_sum`, `stored_mix`), even if something else reads
the bits (`stored_and_read`). A volatile store stays as it is written.

A mask can make one half of a number that was put together needless. In
`846-the-sign-under-a-mask` (`tests/regression/o3`) the halves are joined without
a sign and then read as a signed number. If the mask keeps the top bit, do not
hand it the unsigned value (`sign`, `upper`, `small`): the shift that follows
would copy a zero.

In `778-sums-under-a-mask` (`tests/regression/o3`), a mask keeps the low bits
of a sum. No carry comes down, so leave out a constant that has none of these
bits, also below another sum (`palette_index`). `15 - x` has the low four bits
of `x` inverted (`from_the_left`). Something else may read the sum, or ask for
the same one later (`read_elsewhere`). Make a new sum for the mask then, rather
than change the one that is there.

In `779-both-halves-of-a-vector` (`tests/regression/o3`), functions with the
fact `avx2=yes` do everything twice, for the lower and the upper 16 bytes of
32. Make one [`v256`](../lowir/lowir.md#vectors-of-32-bytes) of the two halves.
Start where both halves end in one place: two masks in one number (`find`),
two stores side by side (`turn`) or two sums of a loop (`doubled`, `sum`). From
there follow the operands as long as both halves do the same. Where they
differ, a `pair` puts two halves together, which costs an instruction. So count
what the whole group saves, more in a loop, and leave it alone if that is less
(`plain`). Two loads become one only if they are neighbours and nothing writes
between them (`written_between`, `apart`).

A mask with every bit set of a comparison with zero needs no mask: `ptestz`
says so itself (`skip_zeros`). Where the mask is read again, keep it
(`first_set`). Do this last, since few other passes have use for the type, and
do not inline such a function into one without the fact.

In `845-every-word-of-a-vector` (`tests/regression/o3`), a program stores a
vector and compares an `or` of all its words with zero, because that is how the
library writes such a test. With `avx2=yes`, `ptestz` asks the vector itself, and
the store goes if nothing else reads the slot (`nothing`, `kept`). Follow the
words from the store to the comparison: every one has to be there
(`three_words`), and nothing may write in between (`changed`). `ptestz` finds the
bits that two vectors have in common, so it needs no `pand`. In `first` these bits
are read after a hit. Compute them there and not in each round.

In `783-a-block-that-clears-upper-halves`, an assembly block with the only
instruction `vzeroupper` stands in the loop. A frontend puts one behind a block
on wide registers, which is right as long as every other vector has 16 bytes. If
you give `sum` a `v256`, that block would clear half of it, so take it out: the
function clears the upper halves itself before it calls and returns. In
`sum_in_halves` nothing has 32 bytes and the block stays.

In `780-a-tag-below-its-payload` (`tests/regression/o3`), a result is one number
with the tag in its low half and the value in the upper half. `x << 32` has the
tag 0 whatever `x` is, so an edge that brings it to a test of the tag can go
past the test, like one that brings a constant. In `walk` two joins ask for the
tag of the same result, and only what `slow` returns has one to test. In
`varying` the shift leaves a bit of the value in the low half, and the test
stays.

In `803-a-tag-in-the-upper-half` (`tests/regression/o3`), the tag lies above the
payload, and a shift takes it out after the join. Find out for each way into the
join which bits of the word are the same every time: a shift or an extension
leaves zeros, and an `or` with a constant sets the rest. A way may also bring a
word whose tag it has just tested, as in `eat`. Take the answer of that test. In
`open` the payload is as wide as the word and reaches the tag.

In `804-indirect-result-fast-guard` (`tests/regression/o3`), a callee taking an
indirect result (`pass=indirect_result`) returns immediately on its clean fast
path while its slow path carries exception cleanup. Partial inlining copies the
fast guard into the caller and leaves the slow path and its cleanup behind the
call; a callee that writes the indirect result before branching stays whole.

In `781-a-constant-that-memory-kept` (`tests/regression/o3`), `even` and `odd`
call each other, so what they do to memory is known only after both were
optimized. Forward memory once more then: in `known` the call leaves the stored
5 alone. The load becomes a constant, and the test of it has one outcome.
Simplify the function again when that happens, or the finished code compares 5
with 5. In `changed` the call may write the value, and the test stays.

In `782-a-result-turned-into-another` (`tests/regression/o3`), `turned` makes one
result of another: selects by the old tag give the new tag and the new value. The
new tag is a function of the old one in two pieces, like the variant in `750`, so
test the old tag. The value in the upper half has no part in that. In
`leaves_a_bit` a bit of the value reaches the new tag, and in `any_bit` the
choice is made by a number that is true when it is 2. Both keep their `select`.

In `723-walks-of-one-loop`, several values move by a constant in every round:
one counts up from zero, one counts down to zero, and a pointer walks to an
end. Two that need the same number of rounds are at their ends in the same
round. Where the loop's test found that one is not at its end, the other is
not either, so at O3 `copied` tests only `left`, and `by_end` only the
pointer. Keep the other test where the steps need fewer rounds
(`two_at_a_time`), where the product that gives the end can wrap
(`product_wraps`), and where the limit is not the same in every round
(`limit_moves`).

In `724-range-test-before-a-switch`, a range test in front of a switch takes
the distance of the word from a constant, as an unsigned number: `word - L`
is below `N`. The words that pass are the `N` from `L` on, and they can go on
at the least value behind the greatest one (`around_the_end`). The switch
tells the same words apart, so its default can answer the range test. In
`one_more` one word passes the range test and has no case. It needs a case of
its own, since the default now stands for the words outside.

In `725-steps-of-a-known-counter`, each loop has a counter that starts at a
constant and changes by constant arithmetic other than an addition: the bits
of an exponent are shifted out, a number is divided by ten, a byte doubles
until it wraps to zero. Follow the counter from round to round, in its own
width, to find the number of rounds. Where it is small, write the rounds out
at O3 as in a counted loop, also when the loop has a second way out
(`until_zero`). Give up after a fixed number of rounds: the counter of
`around` returns to its start.

In `726-a-length-beside-a-cleanup`, each round of a loop loads the length of a
list, stores a number at that place and stores the length plus one. The round
has an exception region with a cleanup around it. The marks where a region
begins and ends write no memory, so from the second round on the length is the
value stored by the round before, and a phi can carry it (`filled`). The store
stays, since the cleanup reads the length. In `filled_with_odd` a call in the
region writes the length, and each round must load it.

In `853-a-guard-beside-a-cleanup` (`tests/regression/o3`), a slot is written
after one call has returned, and the cleanup of the next call reads it
(`guarded`). Guards look like this once they are inlined: values whose destructor
repairs something when a call throws. A cleanup finds what the slot held at the
call that threw. Where a block has calls with different cleanups, ask for each
cleanup whether a call that leads to it comes before the store. If none does, the
cleanup always finds the stored value, and the slot is not needed for it. In
`either` and `open` the same cleanup can be entered before and after the store,
so the slot stays. A cleanup can also stand while other blocks run: in `across`
two of them write the slot before the next call.

In `727-a-long-chain-of-tests`, 40 comparisons one after the other ask about
the same word. One switch, or one look into a table, answers all of them
(`length_of`). A limit on the length of such a chain is sound only to bound the
work of the pass. It has to lie well above the number of variants that real
programs match, or a long match becomes several switches in a row. In
`length_or_next` a test in the middle asks about another word and stays.

In `728-vector-of-stored-scalars`, functions store the lanes of a private
array one by one and then load the whole array as a vector. A processor does
not combine several waiting stores for one load, so the load takes long.
Where memory forwarding knows a scalar of four or eight bytes for each part
of the vector, join the scalars with `vector` operations (`fromi64` and
`punpcklqdq` in `pair`) and drop the load; the stores then have no reader.
Known lanes make a constant (`reversed`). Keep the load when a later store
changed a part of a lane, or when another function can write the array.

In `763-known-lanes-of-any-size`, all lanes are known, and they have one to eight
bytes. More than four of them are not worth a join, but a constant is, whatever
the lanes are (`from_all`, `sizes`). Each byte of the vector has to be known.

In `770-search-with-a-64-bit-index`, a search with two tests for each element takes
four elements at a time, and tests its bound once for them. Compare the index with
the bound less four. For an index of 32 bits you can compute that in 64 bits. One
of 64 bits has no wider register, so a bound that is smaller must not wrap around
to a large one. Mind the least and the greatest bound there are (`signed`), and the
bound that is part of the search (`up_to`).

In `771-copies-of-a-known-size`, a call of `memcpy` for as many bytes as a register
has is a load and a store. A later load of the same bytes then has its value
already (`word`, `half`).

An operation that cannot trap may still have to stay where it is. In
`773-a-count-stays-behind-its-test`, `popcount` is an instruction that only some of
the target's processors have, and the program asks for it first. Neither move it
out of a loop over the test nor make it an operand of a `select`, which computes
both. `ctz` may go anywhere.

In `764-lanes-of-a-stored-vector`, straight-line code shifts the eight numbers of a
stored vector one at a time. Once `758-eight-lanes` turns this into one shift, it
loads what was just stored whole. Forward memory again after that pass, and the
arrays are gone (`halves`).

In `729-a-total-lent-after-the-loop`, a loop adds to a local total, and only
after the loop another function gets its address. Until then no one else sees
the total. Keep it in a register and store it once before the address is taken
(`total`), also if forwarding has already removed the load in the loop and
only the store is left. A cleanup of the loop can take the value of the last
round from a phi (`total_or_note`). In `total_shown` each round lends the
total, so each round has to store it.

In `730-lanes-stored-before-the-loop`, the lanes of `shifted` are stored
before the loop that loads them as a vector. In the loop those stores are long
done and the load costs no more than any operand, so do not join the lanes
there. In `mixed` one lane is stored in the round that loads it: join.

In `731-arrays-in-registers`, a loop over four elements inside `orbits`
becomes straight vector code. After that, each round of the outer loop loads
what the round before stored in the arrays. Look at the memory of a loop again
once its inner loops are gone: keep the vectors in registers and store them
after the last round. In `shown` a function reads the array in each round, so
it stays in memory.

Count the registers before you do this. The inner loop of
`500-interchange-rows` updates a row of 16 vectors, and x86-64 has 16 vector
registers in all. With every one of them kept, the loop saves and restores
registers on the stack instead. Leave half of the registers to the values
within a round: keep 8 of the vectors, and the other 8 in memory.

In `732-fields-of-a-packed-record`, a record of a tag and four bytes is passed
in one integer. The word that packs it holds the tag and three of the bytes,
so no field has a load of its own, and memory forwarding and slot splitting
both stop. Follow each field from where it is cut out of the integer, through
the shifts, extensions and `or`s, to the bytes it was loaded from, and load
just those. A phi with a literal on one way in gets a phi per field
(`number`). Keep the word where a call takes it whole (`kept`).

In `733-values-in-their-own-type`, a value takes a way through another type
and comes back. The low half of a shift of a zero-extended word is the shift
of the word when no higher bit can reach it, so `turn` needs no conversion.
In `weight` the only use of a loaded integer needs its bits as a float: load
a float. In `both` the integer is needed as well, so the load stays as it is.

In `734-steps-on-a-packed-state`, `step` does one of eight kinds of steps on
two words that it takes and returns packed in one integer. As a whole it is
too large to go inline. Where a call names the kind, count only the case that
is left, and count the packing around the call as gone when both sides are in
one body (`mix`). In `any` the kind is not known and the calls stay.

In `737-wide-staging`, two halves of 32 bytes pass through one aligned slot
that is only copied. Splitting the slot into 8-byte fields costs twice as many
loads and stores as its bytes need. Where no access gives a field a type of its
own, keep each full 16-byte piece in a vector, and use narrower fields for a
tail only. Read both inputs before the overlapping write.

In `738-packed-counts`, `digest` takes the address and the count of some words
packed in one 128-bit integer. It is too large to go inline, but its calls
state just two counts. Give each count a body that knows it, and let the calls
that agree share that body. Do this only where every call of a private function
states the upper word, and bound how many bodies you add. In `scan` the count
is not known before the program runs, so it is still cut out there.

In `739-boolean-word-select`, a comparison is both the condition of a select and,
as the low bit of a word, one of its arms. Follow the arm back through that bit
to see that they are one answer, and make one range test of the two comparisons.
In `arbitrary` the word is not a comparison: it can be true with a low bit of 0.

In `840-boolean-byte-loads` (`tests/o1`), every store to the two
slots in `inside` writes one bit. Reading that bit as a byte gives 0 or 1.
Keep that fact across the branches so that the tests for 1, 2 and 3 become
one range test. In `byte` a store writes a whole byte to a slot declared
`i1`. Reading the byte back must preserve all eight bits.

In `841-boolean-byte-select` (`tests/o3`), a signed copy of a byte
tests the same bits as the unsigned byte in the first arm. When both arms
can only be 0 or 1, this select acts as an `or`. In `raw` the first arm can
be 2. The select then gives 2, but an `or` with 1 would give 3.

In `741-loops-that-take-one-way`, the values that go round a loop start as
constants, and all its tests ask about them alone. Then nothing is left to
decide when the program runs. Follow the loop from its entry with these
values, at each phi with the value of the way that you came, and replace it by
what holds where it ends. A phi can also take a value from before the loop, as
in `after_101_turns`: there the answer is one of the parameters. Stop at a test
whose answer you do not know, at an instruction with an effect, and after a
fixed number of instructions, so that `without_end` keeps its loop.

In `742-a-byte-in-every-place`, an array of equal bytes is read as one number.
Its slot becomes a value, and each byte is then an `and` that makes room and an
`or` that fills it. Follow these back and note which bytes of the word hold the
byte and which are zero. When it is in every place, the word is the byte times
`0x0101...`. The value must fit in a byte, as `more_than_a_byte` shows.

In `743-a-pair-with-one-new-half`, a loop keeps two numbers in one word. Each
round it reads both, and puts one back with an `and` of the old word. That `and`
does not need the whole word: only the `or` behind it reads it, and only the phi
reads the `or`. Give each half its own phi, as in `662-packed-phi`.

In `744-wasm-table-in-a-number` (`tests/regression/o2`), addresses have 32 bits.
Ask the target for the size of an address before you decide that a copy to a
number and back changes nothing.

In `750-fill-with-an-address` (`tests/regression/o2`), two addresses fit in
one 64-bit store on WebAssembly. To repeat an address in both halves, copy
its bits to a 32-bit integer before zero-extending it. Try an address with
bit 31 set. Sign extension would change the upper half. Read your output
back at `-O0` to check that the conversion takes an integer.

In `746-a-pair-through-two-joins`, such a word passes from one phi to another.
A phi that reads another one whole does not rule out the split if its own uses
read only halves. First assume that every one of these phis can be split. Then
take back each that has another use or a value without halves, together with the
phis that need it, until nothing changes.

In `747-floats-in-a-word`, the halves are the bits of floats. Give a phi the
float type when each value that it takes is a copy of a float or a literal and
each use is a copy back. Load and store the two floats on their own when the
word has no other use. Loop fields are promoted late, so look for these words
again after that. A volatile store stays one store, as in `tell`.

In `748-an-address-that-is-never-null`, the address of a declared function is
compared with null. Another object defines that symbol, so its address is not
null, just as for a symbol that is defined here. The phi in `called` then only
repeats the first test. A weak declaration may stay without a definition, and
its address is null then (`called_if_there`).

In `749-one-byte-cut-twice`, a word is cut to a byte directly and by way of 32
bits. Both have the same low bits, so give them one value number. Take the first
cut away only if the second one was its only reader. With other readers it stays
anyway, and the word would have to be kept beside it.

The first cut stays when it takes a half out of an `i128`. In
`796-a-byte-of-a-half` (`tests/regression/o2`), a pair arrives in one `i128` and
only a byte of its second half is needed. The half is a word that already lies in
a register. A byte cut from the `i128` needs the shift of all 128 bits first, and
most processors have no register to do that in.

In `797-a-part-below-many-others` (`tests/regression/o2`), a word is put together
from eight bytes and its first byte is read again. A rule that takes one other
byte away has to be applied seven times. Look at an instruction again when you
have rewritten it, with a limit, and not only in the next run of the pass: a run
that finishes what it starts leaves nothing to a second one, which you can leave
out then. Give instructions that you insert their final form for the same reason.

In `798-a-vector-loaded-in-halves` (`tests/regression/o2`), a vector is copied
through a variable in two words. Joined in registers, the words take two loads and
three moves. Load both at once if they lie next to each other and nothing between
the two loads can write there. The store into the private copy cannot (`signs`),
but a store through another pointer can (`signs_between`).

In `801-a-word-below-its-first-field` (`tests/regression/o2`), a search compares
the first field of a record before it copies both. The load of the word for the
copy reads the field a second time. Load the word in place of the field and take
the field out of it, if nothing writes the second one before it is read
(`changed`). What a load says of its integer, like `below 3`, does not hold for
the word (`limited`).

In `799-a-mask-between-three-phis` (`tests/regression/o3`), the marks of a group
share a word with a half that nothing reads. Give them phis of their own as in
`662-packed-phi`, although the rest of the word passes through several phis before
it comes back to the first one. If one of these phis is read as a whole, the
others stay whole as well (`last_word`).

In `800-pointers-side-by-side` (`tests/regression/o2`), two pointers go through a
loop and one is always 4 bytes above the other. Compare what each way into the
loop gives them. If the distance is the same everywhere and one of them is only
an address of loads and stores, compute it from the other one: an access adds a
constant for free, while two pointers take two registers and a move in each
round. In `apart` they move by different steps.

In `802-a-branch-on-a-stored-flag` (`tests/regression/o2`), a branch reads the
lowest bit of a byte. If only branches read that bit, give them the byte with a
mask of 1. The mask then becomes part of the test, and the byte can stay in
memory. A bit that is stored as well has to be made anyway (`kept`). Do this
late, as other rules look for the truncation. A branch of WebAssembly takes 32
bits, so cut a 64-bit number there first.

In `750-a-variant-found-by-a-mask`, the number of an enum's variant is computed
from a tag without a branch: `tag - 250` where that is below 2, and 2 anywhere
else. This is a function in a few pieces, each of them a constant or the tag
moved by one. A comparison of it with a constant holds in some of the pieces. If
these are one value of the tag, one side of a bound, or one range, compare the
tag itself. In `two_places` they are two separate values.

In `751-two-shifts-that-rotate`, two shifts and an `or` make one rotate
instruction. Count them as one when you price a body for inlining, as you do for
an address that is folded into a load. The shifts in `mix_apart` do not add up
to the width of the word.

In `600-field-projection` under `tests/driver/o3`, shift a read's mask
back to find the bits it needs. In `decode`, writing the check bits leaves
the count and flags intact. In `replace`, all three writes together
overwrite every bit of the input, so the result need not depend on the
old word. In `overlap`, the read spans a field boundary and needs bits
from both the old word and the new value.

In `600-popped-record` under `tests/driver/o3`, each push writes
individual 32-bit fields. The next pop can read those fields immediately.
Keep the reads separate when splitting the record and when combining
adjacent moves. A single 64-bit load spanning two recent stores may
have to wait for both stores to reach the cache.

In `600-selected-values` under `tests/driver/o3`, the inner comparison
chooses a reference. When both possible values are known at the read,
choose between those values directly. In `bounds`, preserve the order
of the floating-point operands. Ties (including opposite signed zeros)
and unordered comparisons must still choose the same operand. In
`changed`, the reference is chosen before a store. Use the new value
if the reference points to the updated variable.

In `600-byte-distance` under `tests/driver/o3`, subtract each pair of
unsigned bytes after widening them. The signed difference fits in the
range −255 through 255. Use `psadbw` to sum the absolute differences of
sixteen pairs directly. Combine both halves, include the initial sum
once and process a short tail without reading beyond either input.
The signed bytes in `signed_row` have different values for the same bits.

In `752-bytes-that-match`, a loop counts the bytes that pass a test. A lane of
the counter's width would take four or eight vectors for sixteen bytes. Keep the
marks in bytes, and add up those of each half with `psadbw` in every round, so
that no byte can overflow. The two 64-bit sums are added after the loop and cut
to the counter's width. `numbered` stores each count and stays as it is.

In `862-neighbors-share-a-wider-lane`, other sums are wider than their numbers as
well. Add each two neighbors in a lane of twice their width, so that every round
reads whole registers. `psadbw` against zero adds bytes; turn over the highest bit
of signed ones, and take off 128 for each. `pmaddwd` with ones adds signed words.
For all others extend both halves and add them. A count of tests on wider numbers
leaves a one in the lowest byte of a lane, and `psadbw` adds these as well.

In `863-products-of-narrow-numbers`, the sum adds products. Extend bytes to words,
which `pmaddwd` multiplies and adds in pairs. Put the two halves of word products
together from `pmullw` and `pmulhw` or `pmulhuw`. `pmuludq` takes each second number
of 32 bits, so shift the others down for a second one. Before you choose an
instruction, look at the largest products: two of them must fit in the lane. SSE2
cannot multiply signed numbers of 32 bits this way, so `unsupported` stays as it is.

In `753-an-empty-block-in-a-loop`, the assembly block has no text and one
pointer operand. It is there to be opaque: its memory effect holds, but it leaves
all registers alone, unlike a call. So an address that is cheap to make again
after a call can still move out of this loop. Do not move the load of
`read_again`.

In `754-passes-left`, the counter of a loop is read only by its own step and the
test at the end. Start it at the number of passes and count down to zero. The
subtraction right before the test already sets the flags, and the bound needs no
register in the loop. A loop that ends on `next < bound` makes one pass for a
bound of zero, where the new counter would wrap. Change it only behind a test
that there is a pass at all (`guarded`), or for a constant bound (`hundred`).

In `755-a-name-from-a-table`, the last passes over a function find that a length
is constant, and compare eight bytes in place. Run these passes at the level that
was asked for, like the ones before. At O2, the comparison keeps the `xor` of the
two words.

In `825-a-few-bytes-as-numbers` (`tests/regression/o2`), only the equality of a few
bytes is asked for. Load a word of each side, and for what is left the smallest
piece that ends where the bytes end: 21 bytes are two words and a third that
overlaps the second (`twenty_one`). The address of a text is known where it was
loaded from a constant table, even as a number that is then copied to a pointer:
the bytes of `is_the_name` are part of the comparison.

An array of 24 or 56 bytes is as good a number. In `772-equal-bytes-in-words`
(`tests/o2`) the equality of up to 64 bytes is the `or` of eight pairs of words at
most, which costs less than a call and the registers that it takes. Stop there
(`equal_65`). Which side is less is another question, and stays a call (`less_32`).

In `756-an-object-reached-one-way`, a parameter has the fact `alias=exclusive`
(`../pa8/lowir.md`). A store through a pointer from memory then leaves the
object alone, so its fields can stay in registers. Work out for each pointer of
the function whether it can be derived from the parameter. A pointer that is
loaded can be, once the parameter was stored or passed to a function that keeps
it (`kept`), but not when the function only used it (`lent`). Two pointers that
compare equal can still differ in this. Do not put one in place of the other
at a join or behind a test (`chosen`, `walked`). If a pass asks while it
replaces values, some have users and no definition any more. Assume that such
a value can be derived from every parameter (`read_back`).

In `757-parts-of-a-word`, four elements are loaded as one word, and shifts and
truncations take it apart again. Load each element from its own place. Keep the
word when something needs all of it (`whole`).

In `836-a-tag-beside-its-number` (`tests/regression/o3`), the test takes the tag out
of such a word, and one way behind it takes the number. Load both in front of the
test: the second load replaces the shift (`number_or`). If no part is needed before
the branch, it would only be one more load on the other way (`only_later`).

A part of such a word can be known although the word is not. In
`838-a-tag-that-is-always-there` (`tests/regression/o3`), the byte that the test cuts
out was put there as a constant, and the number beside it does not reach into it.
Follow the part back to the constant, and take its sign from the type of the part
(`below_zero`). Without the test, the loop in `spaces` has one way out and becomes a
vector loop. If a variable bit reaches into the part, compute it (`mixed`).

In `758-eight-lanes`, straight-line code does the same to eight neighbours of 16
bits. Start at the stores and follow the operands back, eight at a time. Results
that are in a vector already need no load (`in_turn`). Before you move a load,
look for a store in between that may write what it reads (`overlapping`).

In `808-half-a-vector` (`tests/regression/o3`), only two neighbours of 32 bits do
the same, as `x` and `y` of a point with three coordinates, or four of 16. Fill
the lower half of a vector: load and store it as an `f64`, which moves eight
bytes, with `fromf64` and `tof64` in between. Try the full width first. Among
five neighbours, look for the four that agree (`shifted`). If one of the two was
stored alone just before, load them one at a time (`just_written`): a load
cannot take its bytes from two stores, and waits until both have reached the
cache.

In `811-again-where-it-is-rare` (`tests/regression/o3`), one instruction reads a
floating number, and others read it behind a branch. On x86-64 an instruction
takes one operand from memory, and it overwrites the other one. So a number that
is kept for later costs a load, a copy and a register. Load it again behind the
branch. Look at every way that leads there: nothing on it may write to memory
(`stored`, `on_one_way`). Leave the number in its register if a loop reads it
(`in_a_loop`).

In `759-rows-of-bytes`, a pixel is a word of four bytes, and each byte is widened
to 16 bits before it is used. A byte of every fourth place is a row. Take a row
out of two vectors of pixels with a mask or a shift and one pack, and interleave
four rows to store the pixels. Load a vector only if the program reads its last
byte too (`every_other`).

In `760-a-byte-and-its-extension`, one test reads a byte and the next one its
zero extension. Express both as ranges of one of the two before you join them. A
mask of the upper bits that is compared with zero is a range as well, but the
one in `holes` is not.

In `761-bytes-that-nothing-writes`, a parameter has the fact `alias=readonly`
(`../pa8/lowir.md`). A load from its first `object_bytes` bytes then gives the
same value everywhere in the function, also after a call that could write
anything. Use an earlier load that dominates it, and move it out of a loop even
if the loop has such a call. These bytes can always be read, so a test in front
of the load does not matter. In `further_on` the bytes lie behind them.

In `762-wasm-address-in-a-slice` (`tests/regression/o2`), a slice is one number
with its address in the lower 32 bits. An address has no more bits on this
target. So look for the part of the number that these bits come from, and use
that one. In `overlapping` and `aligned` other bits have a part in them.

In `764-wasm-pairs-in-one-number` (`tests/regression/o2`), a slice is again one
number, and here both halves are used. WebAssembly has registers of 32 and of
64 bits, so split only the numbers that the program packs and takes apart.
Values that flow into each other through phis, selects and bit operations are
split together or not at all: count for all of them what it saves and costs. A
load becomes two, which also do not wait for each other when the halves were
stored one by one. `product` needs the whole number, and the copy in `bits` all
of its bits.

In `765-wasm-fields-in-a-loop` (`tests/regression/o2`), the fields of one object
are read in a loop. A WebAssembly load has an offset of its own, and the sum
with it does not wrap. A step at a constant offset that is `inbounds` does not
wrap either, so it costs nothing beside its load: leave it there. In front of
the loop it would need a register, or a place on the stack. Move it if the
address itself is needed, as in `held`, or if it may wrap, as in `wraps`. When
you split a copy or a wide access, as in `moved`, state that the parts are
`inbounds`: they lie in the object that was accessed.

In `788-wasm-counters-in-step` (`tests/regression/o3`), two counters of a loop
move by the same amount. In opposite directions their sum stays the same (`fill`),
otherwise their difference does (`along`). If only an `==`, a `!=` or a branch
reads one of them, compare the other one instead and find its end in front of
the loop. This also holds where the numbers wrap, which `<` would not survive.
A machine that sets flags in its subtraction has nothing to gain, but
WebAssembly has no flags. Keep a counter that something else reads (`both_read`)
or that takes other steps (`faster`).

In `766-counter-as-wide-as-an-address` (`tests/regression/o2`), an address has 32
bits. Widen a counter for its indexes only where an address is wider than the
counter. When you unroll a loop, spell the later addresses of a group as steps
from the first one. That needs a counter as wide as an address, not one of 64
bits.

Such a counter still needs the rest of what widening does. In
`814-neighbours-at-a-short-counter` (`tests/regression/o3`), a round reads four
numbers at `%at`, `%at + 1`, `%at + 2` and `%at + 3`. Take the constants out of
these sums and into the addresses, as for a counter that became wider. Then all
four are steps from one address, and a vector can take them. For an access
without a vector, the constant can go into the offset of the instruction.

In `815-an-index-in-32-bits` (`tests/regression/o2`), C++ computes the distance to
an element in 64 bits, where an address has 32. Addresses wrap there, so only the
lower half counts. Leave the extension out and multiply in 32 bits, or let the
size of the element say the factor. Keep a product that is not an index.

In `818-sparse-private-slot-copy` (`tests/regression/o3`), a large private slot
is written only by a single discriminant store (once a dead unwind handler is
stripped and cleaned up) before a whole-object copy. Forward the sparse stores
directly to the copy's destination instead of copying thousands of uninitialized
bytes, while keeping copies whose writes span other blocks or whose destination
is less aligned than the stored scalar.

In `819-subrange-read-originals-and-readonly-copy` (`tests/regression/o3`), a
private slot receives identical large copies into a sub-range across branches
alongside disjoint scalar stores to a sibling field, and a copy from a
`readonly` parameter survives an intervening call. Forward the sub-range copies
from the original without being blocked by the disjoint field stores, while
keeping copies when a write overlaps the copied range or the source is not
`readonly`.

In `820-large-tuple-slot-split-and-move-sharing` (`tests/regression/o3`), a
non-escaped object slot larger than 512 bytes (such as a `(Large, u8)` tuple)
is accessed only through disjoint sub-ranges alongside a `CopyObject` sub-range.
Split the slot into its disjoint components so scalar fields promote to
registers and exact-size sub-object slots coalesce through move sharing.

In `832-arm-a-constant-in-four-parts` (`tests/regression/o3`), a hash takes four
instructions for its factor each time. If one use of a constant lies on every way to
another one, keep it in a register from there. In `hash_one` neither use does. Do not
keep it across a call.

In `834-a-case-kept-in-the-top-bit` (`tests/regression/o2`), 2^63 stands for a list
that is not there, since no list has that many elements. If a number is at most 2^63,
only 2^63 itself has the top bit, and a comparison with zero finds it without the
constant. That needs a bound for the number (`any_number` has none). The equality
says more to the other passes, so do this after them.

In `837-arm-one-way-back-for-all` (`tests/regression/o2`), a loop moves its pointer
on first, and each `continue` hands the same address to its start. On Arm64 every one
of these ways has a move and a jump. Lead them to one new block that has the move
once. Ways with different values stay apart (`steps`).

An unsigned remainder by a power of two is a mask. Write it as one, for the other
rules know masks (`824-a-remainder-that-is-a-mask`, `tests/regression/o2`).

In `763-counters-end-with-their-loop` (`tests/regression/o3`), a loop moves on a
position that the code around it uses too. An engine for WebAssembly gives the
values that phis join one place, which can be in memory in a large function.
Where a counter of the loop is known on the way out, so are all that move with
it: compute them from their first values, and no phi outside needs those of the
loop. The first test may already find the counter past its bound. A test that
is not in each pass can find it far behind.

In `740-address-in-each-thread` (`tests/host/o2`), a switch chooses one of
several thread-local variables, and a global is set to the address of another.
Each thread has its own copy of the variables, so none of these addresses is
the same in the whole program. Do not put them in a table or in the initial
value of a global: compute them in the thread that uses them.

In `749-fold-after-failures`, the first and last calls to `fold` both pass
zero. Each can shrink to a single call to `side`. The sixteen calls between
them each leave a long chain of calls. If you limit how often you try a
large function, check the limit even when you have seen the arguments before.
Compare the output with one worker and several. A worker that looks ahead
must make the same decision as one that visits the calls in order.

The guarded-publication fixture (`600-guarded-record-publication`) asks
`publish` to write the result without a whole-object staging copy. One
approach writes the final fields directly on the fast arm and initializes
the local record on the arm that passes its address. Preserve the final
writer of every byte, updates made by the call, and the result read after
the branch. The partially overwritten record is a control. Preserve its
unwritten bytes even if you leave its copy in place.

The private-snapshot fixture (`600-private-snapshot-unwind`) asks
`inspect` to avoid an extra whole-object copy. Reading the needed fields
from a proven private snapshot or passing the saved fields to a closed
internal callee both fit the bounds. The saved values must survive writes
through an alias to the original object and remain available during
unwinding. Keep every observable cleanup and any externally visible
calling convention. The repeated-query and private-snapshot outcome checks
run in the Linux x86-64 course lane.

The object-transfer fixtures use equivalent value-copy and whole-object
memory forms. Preserve when each snapshot is taken while meeting their size
bounds. Boolean-storage fixtures also read through byte types: preserve
arbitrary byte writes, escaped storage and volatile accesses. Counter fixtures
include nonnegative loops, negative starts and wrapping counters; any arithmetic
simplification must preserve all of them.

Coupled loop values can also bound each other. Meet the bounded-search and
averaging fixtures' arithmetic bounds while preserving signed rounding,
overflow, every entry seed and computations observed before a guard.

When a short loop has a second bound, check whether it has room for every
iteration before choosing a fully unrolled path. Use a comparison that also
works near the signed limit. Check the empty range, the short tail and the
values and stores that reach the exit from each path.

When every packed use of an induction value truncates it, consider keeping
the packed counter at the narrower width. Check wraps at that width and keep
the full-width value wherever addresses, exit conditions or scalar iterations
observe it.

Boolean conditions may pass through selected zero/one values and integer
retypes. Meet their quality bounds while preserving actual narrowing of
arbitrary integers; a nonzero value can become zero when narrowed.

Meet the conditional-store fixtures' branch and store bounds while preserving
the selected values, cursor updates and empty-input behavior. Keep alias reads,
callbacks, volatile accesses and potentially trapping work correctly ordered
and conditional.

Large-object fixtures combine indexed payloads, recurrent scalar fields and
whole-object snapshots. Meet their bounds while preserving every copied byte
and the time each snapshot is taken. Keep volatile accesses and overlapping
field views observable.

Private-allocation fixtures include pointers loaded from older objects,
published addresses and opaque callees. Remove repeated reads only when their
memory cannot change; an allocation's freshness alone does not establish that
its address stays private.

Recursive-dispatch fixtures bound redundant call layers around loop work.
Preserve recursive exits, argument effects, unwinding and the stated code-size
bounds; the tests do not prescribe a particular call-graph algorithm.

Private fields accessed through signed and unsigned views of one width should
remain eligible for scalar replacement. Preserve bit patterns, each reader's
interpretation, Boolean conversions, true overlaps and observable accesses.

Whole-vector values stored in private aggregates can remain whole through
copies and zero initialization. Use typed access and escape facts to avoid
scalar memory round trips; preserve observable writes and volatile accesses.
If a loop transformation exposes fixed vector fields, check the aggregate
again. A pointer stored into its own aggregate can become dead after its
last reader disappears. Preserve self-references that can still be observed.
Unrolling a short outer loop can expose constant indices in an inner loop.
Check the cost of the resulting code and the values it keeps live across
the remaining loops.
Packed shifts whose count becomes constant may use immediate operations,
with oversized logical counts producing zero and arithmetic counts retaining
sign fill. Equivalent implementations satisfy the same behavior and bounds.

#### Identical functions

Sometimes two local functions do the same work under different names.
**Folding** lets both sets of callers use one definition. Preserve the
results, side effects, calling convention and all observable identities.
Honour `no_inline=yes` even when a call can use a different definition.

In [600-local-calls](tests/o2/600-local-calls.t), `@root` calls two internal
helpers in succession. Each adds one. Calling `@root(40)` must still give
42. The [budget](tests/o2/600-local-calls.ref.expect) allows at most two
function definitions in the entire output, including `@root`. Either
helper can survive. Declarations do not count. Choose your own algorithm,
instruction sequence and pass order.

The other `-O2` cases test where sharing is safe.

* [600-recursive-copies](tests/o2/600-recursive-copies.t) has two copies of
  a mutually recursive pair. Fit the caller and one pair into three
  definitions. The two base cases give different results.
* [600-different-leaves](tests/o2/600-different-leaves.t) has two call
  chains that differ only at the bottom. The caller must still see the
  difference after two layers of calls.
* [600-observed](tests/o2/600-observed.t) stores a helper's address in a
  global. Keep that helper callable through the pointer. The direct call
  can use it too, leaving at most two definitions including the caller.
* [600-distinct-addresses](tests/o2/600-distinct-addresses.t) stores both
  addresses. The functions return the same value, but the two pointers
  must still compare unequal.

Before removing a definition, check its binding and every use of its
symbol. A direct call can be redirected. A reference in data, an alias
or assembly can expose the function's identity. Preserve required
external definitions, entry points, code labels and adjustment thunks.
A replaceable function may have a different body when linked.

Run one case from the assignment directory with
`make check TEST=tests/o2/600-local-calls.t`. The Perl runners check the
definition limit, validate and lower the output, and compare executions.
The test driver is added after optimization, so its functions do not
count towards the limit.

### Design Notes (Non-Normative)

The fixtures are small; the optimizer's real input is PA35's self-build of
the whole compiler, where functions are large, calls sit inside loops and
most bodies have cleanups. A few principles matter there more than any one
pass:

- Run the passes over each function repeatedly, to a fixed point or a
  budget, rather than once over the program. Inlining exposes constants that
  folding removes, which exposes branches that simplification removes, which
  shrinks callers below the inlining threshold.
- Count what every admission rule excludes. A rule that skips a function
  for its size, its exception handling or a call in a loop costs nothing on
  the fixtures and may exclude most of a real program; know the fraction.
- Keep facts that cost nothing to keep. `typed`, `nowrap`, `exact`, `below` and `inbounds` come
  from the lowering (`../pa8/lowir.md`, "Instruction Facts"); an optimizer
  that preserves them through copies and drops them where it speculates can
  use `typed` to keep a value in a register across a store of another type.
  An inbounds element address compares equal to null exactly when its base
  does; plain wrapping addresses require their original comparison. Preserve
  this distinction through address merging and conditional speculation.
  Functions with persistent code addresses can still forward private storage
  across ordinary internal joins. Addressed entries retain their memory state
  and cannot acquire phi inputs from indirect edges.
  Equal loop-carried values may depend on each other through several joins.
  Prove equality by matching their incoming edges and external values.
  Equal literal values may use different spellings. Preserve distinct seeds,
  updates and predecessor choices. Bound the proof work.
  When a packed integer load supplies only one byte-aligned floating field,
  reading that field directly can avoid unpacking work. Preserve snapshot
  boundaries, volatile and atomic access widths, and the exact bits of floating
  fields. A reinterpreted field does not inherit the wider load's alias type.
- When an optimization makes the output slower because the backend lowers
  the result badly, fix the backend. Withholding the optimization leaves both
  problems in place, and the rule that withholds it has to be found and
  undone once the backend improves.
- Know what blocks inlining in real code. A callee that contains exception
  instructions is the common case (any destructible local and a call), and
  LowIR's handler edges are implicit (see PA21's handout). An
  optimizer must track the handler stack or prove the copied regions no
  longer needed. Every normal and exceptional path must leave balanced state.
  An `eh_try` landing that pops its own record with `eh_end` needs a
  targetless `eh_cleanup` to retain that record on entry, as specified in
  [LowIR's exception-handling contract](../lowir/lowir.md#exception-instructions).
- An ellipsis alone does not require a separate call frame. A small function
  that never inspects its unnamed arguments can be substituted like a fixed
  argument function, preserving every argument's evaluation and cleanup.
  `va_start` and `va_arg` require a separate proof about the argument area.
- A block that calls a `cold=yes` function is rare, like a block that reaches
  a `return=noreturn` call. A cold callee larger than its call is usually
  better left a call, and a cold function gains little from copies of its
  callees. A small cold callee may go inline; keep its path rare afterwards,
  for example with an `unlikely` prediction on the branch into the block.
- A function that only forwards a call and returns its result may not need a
  separate call at each use. Preserve argument order, conversions, object
  materialization and cleanup when composing such boundaries.
- For library math rewrites, use the effective call boundary. A direct
  call with an explicit boundary can have effects beyond the result and
  `errno`, including reads and writes of floating-point state. Preserve
  reads of `errno` after a call, including direct symbol references and
  reads of its object representation through a pointer.
  When merging trigonometric calls, preserve the error each call can
  set if a store or another call may change the error number between
  them. Check every path through a control-flow join.
  For a fixed-exponent `pow` or `powf`, prove that the replacement arithmetic
  preserves the required error behavior, or leave a library call for inputs
  that can raise a range or pole error. Evaluate the arithmetic only on a
  path where it is safe.
- A write fully replaced through the same address before any possible read
  need not reach memory. Address identity can prove this even when an array
  index is dynamic. Preserve alias reads, volatile and atomic accesses,
  callbacks, exceptional paths and bytes a partial write does not replace.
- A complete constant-byte fill can determine later integer reads through
  varying indices. Preserve other writes and observations; the object-content
  fixtures include pointer merges, partial fills and escapes. No particular
  propagation pass is required.
- A conditional choice between fields can sometimes use one indexed address
  and one read. Prove the bit test and byte offsets, preserve which address
  is accessed, and keep volatile reads and memory dependencies observable.
  Account for element scale, negative offsets and unaligned fields without
  adding redundant address work.
- Cases sharing one destination may describe an interval. Preserve widths,
  signed boundaries, holes, default behavior and guarded effects when exposing
  that choice to simplification or predication.
- Combining independent operations can expose new loop-invariant work.
  Recheck affected loops without moving reads or trapping work onto paths
  where they did not execute, or changing floating-point evaluation order.
- Keep the optimizer's own work bounded. PA35 compiles the whole compiler
  at `-O3` with this optimizer; [the design notes](design-notes.md) describe
  how to avoid repeating work.

The sidecars state observable outcomes and output-size limits. Consult the
[design notes](design-notes.md) for the reasoning behind possible approaches.

### Further improvements

Once the course checks pass, investigate work that repeats on hot paths. The
design notes cover newer examples: keeping table lookups and object fields in
registers, simplifying library math, specializing calls, unrolling bounded
searches, and computing independent values in vector lanes. These are useful
directions for experiments; they add no named-pass requirement to this
assignment. Vectorization and interchange remain optional.

Independent scalar values carried around the same loop can also share
vector lanes. Look for matching updates and account for packing at entry,
extraction at exit, and any extra shuffles inside the loop. Keep the
operation order within each lane and compare the cost with the scalar
version for the selected target.

Packed integers may contain fields a later reader never uses. Track the
possible bits through masks, conversions and shifts before simplifying a
slice. Preserve clipping at the original width, shared readers and effects
whose result bits are discarded; avoid duplicating shared computations.

For each experiment, first write a small behavior test with runtime inputs.
Include the cases that invalidate the proposed shortcut: aliasing and overlap,
zero iterations and short tails, an early exit, calls and exception paths,
negative values, NaNs and signed zero where relevant. Run optimized LowIR
through the reference backend at `-O0` to check the optimizer independently,
then check the source and serialized-LowIR object paths together. A good
optimizer can retain a guarded scalar path when a proof fails.

Judge the benefit by work removed or by a generous size bound, and measure
larger workloads as described in PA34's design notes. A shorter dump alone may
increase register pressure or delay a division. Keep compile cost and code
growth in the comparison. See [the improvement exercises](improvements.md)
for supplied inputs, scalar oracles and optional measurement commands.

### Validation Modes

Successful outputs must pass the LowIR structural validator, the fixture’s
`.ref.expect` predicates, the object-lowering check and, for inputs with
an entry function, the execution check through the reference backend.
Source-driver cases also compare execution before and after LowIR
serialization. Failed cases are checked by exit status. See Quality Bar
for the sidecar syntax.

### Testing

From this assignment directory, run:

```sh
make test
```

Before moving on, run `make test-report-through-pa33` from the repository root.

`make test` runs:

- `tests/o0`
- `tests/o1`
- `tests/o2`
- `tests/o3`
- `tests/driver/o0`
- `tests/driver/o1`
- `tests/driver/o2`
- `tests/driver/o3`
- `tests/host/o1`
- `tests/host/o2`
- `tests/object-roundtrip`


These directories are organized by tool mode and validation mode, not by N3485
source-language clauses.

- `tests/o0` runs `lowiropt -O0` on handwritten LowIR.
- `tests/o1` runs `lowiropt -O1` on handwritten LowIR.
- `tests/o2` runs `lowiropt -O2` on handwritten LowIR.
- `tests/o3` runs `lowiropt -O3` on handwritten LowIR.
- `tests/driver/o0` runs `cppgm --emit-lowir -g0 -O0` on source programs
  whose boundary facts come from attributes that PA27-PA30 introduce (GNU
  `noinline`, `pure` and `const`, `[[noreturn]]`) and from PA33's GNU `cold`:
  the C++ lowering's own output, compared as PA10-PA23 compare theirs, facts
  included.
- `tests/driver/o1` runs `cppgm --emit-lowir -g0 -O1` on source programs.
- `tests/driver/o2` runs `cppgm --emit-lowir -g0 -O2` on source programs.
- `tests/driver/o3` runs `cppgm --emit-lowir -g0 -O3` on source programs.
- `tests/host/o1` and `tests/host/o2` build host-compatible objects at their level,
  link them with the host compiler and check program output and exit status.
  They cover nested catches and shared normal/handler continuations after
  optimization; PA26 retains the
  corresponding unoptimized EH coverage. These `.t` anchors use `.t.N`
  companion sources (`.t.N.lowir` for handwritten LowIR) and the ordinary
  host-link result sidecars.
  Equivalent ABI entries can share retained code after inlining without losing
  their names or cross-unit availability. The footprint check permits either
  entry to hold the body, aliases or forwarding entries; it does not prescribe
  instructions. Keep the equivalence proof independent of inline profitability
  and preserve it through LowIR serialization.
  An adjacent `.flags` file may select additional driver options, including
  the disabled-strict-aliasing case's `-O2 -fno-strict-aliasing`.
- `tests/kernels` supplies the six required dynamic quality checks described
  above. `make test-kernels` runs these independently.
- `tests/improvements` supplies optional vector, memory traversal and scheduling
  experiments. `make test-improvements` checks their behavior and reports work
  without a speed threshold; see [improvements.md](improvements.md).
- `tests/object-roundtrip` compares direct `cppgm -c` output against an
  object produced by `cppgm --emit-lowir -O0`, then `lowiropt -O0`, then
  `cppgm -c` on the rewritten LowIR file. This checks that object emission
  can be reconstructed from serialized LowIR instead of from hidden frontend
  side data, and that `lowiropt` reads and writes every fact a host object's
  LowIR states. These tests may be standalone `.cpp` files or symlinks to existing
  `.t` harness cases; a selected `.t` test expands to its numbered `.t.1`,
  `.t.2`, ... source files when those sidecars exist. The harness checks
  no-debug objects at `-O0`, `-O1`, `-O2`, and `-O3`. A
  GNU-section reducer additionally checks the global-section and relocation
  relationships in both objects rather than relying only on byte equality. A
  `default-no-optimization` case also checks that omitting `-O` matches
  explicit `-O0`. A parameter-object-extent case additionally makes O3 object
  shape depend on a source-produced member-object boundary, so byte equality
  checks compiler-object and textual LowIR transport of that fact.
  Equivalent function entries mixed with global definitions must also remain
  stable across the two paths.

Run the debug metadata preservation lanes with:

```sh
make test-debuginfo
```

This also runs `tests/object-roundtrip` in debuginfo mode, comparing direct
`cppgm -c` output against LowIR-input `cppgm -c` output with
`-gline-tables-only` at `-O0`, `-O1`, `-O2`, and `-O3`.

`make test-debuginfo` runs:

- `tests/debuginfo/o1`
- `tests/debuginfo/o2`
- `tests/debuginfo/o3`
- `tests/debuginfo/driver/o1`
- `tests/debuginfo/driver/o2`
- `tests/debuginfo/driver/o3`

The direct debug-info tests run `lowiropt -O*` over LowIR containing
`!dbg(...)` metadata. The driver debug-info tests run
`cppgm --emit-lowir -gline-tables-only -O*` and check that source locations
survive the source-to-LowIR optimizer path: the locations of
`../pa8/lowir.md` "Debug Locations", which each surviving, moved or copied
instruction keeps.

A unit that [states names for debuggers](../lowir/lowir.md#unit-and-function-names)
must come out as it would without any record. [The check](../scripts/check_debug_names.py)
takes every input of this lesson, gives each instruction a line, each slot a variable
and each function a name, and compares the optimized text and the object file with those of
the plain input. Three things are easy to get wrong:

- A pass that merges equal instructions finds that their lines differ. Merge them and
  keep one of the lines.
- Two slots that are never used together can be one, even if both are variables. Drop
  the records of both, since a debugger could not tell which one the slot holds. A unit
  with variables and *without* names keeps its slots apart
  ([both cases](tests/debuginfo/o3/)).
- A [copy of a function](tests/debuginfo/o2/200-a-copy-has-the-name-of-its-function.t)
  made for some of its callers has the name of the original.

For each LowIR `.t` test, the harness records the tool exit status and compares the
generated output against the oracle for that test directory. Failed reference
cases are judged by exit status; successful reference cases are judged by the
directory's LowIR validation mode. Outside `tests/driver/o0`, the comparison
validates the facts of `../pa8/lowir.md` "Facts The C++ Lowering States" but
does not compare them: an optimizer may add a fact it proves, such as
`unwind=no` on a function whose body cannot throw, or drop one.

### Out Of Scope

PA33 does not require:

- input programs to arrive in SSA form
- PRE that requires critical-edge splitting, speculative trapping operations,
  or an unbounded insertion/fixed-point schedule
- alias-driven aggressive dead-store elimination
- partial unrolling, peeling, vectorization, or loop transformations beyond
  the bounded transformations needed by the fixture expectations; optional
  experiments are described in [improvements.md](improvements.md)
- machine-IR scheduling or register-allocation optimization
- unbounded interprocedural cloning, externally observable ABI changes,
  semantic body merging, or indirect-call specialization
- size-specific `-Os` or `-Oz` behavior

### After PA33

Later optimization tests build on this assignment by optimizing after LowIR has
already been lowered to machine IR. PA33 focuses on the LowIR optimization
pipeline and the `lowiropt` contract and quality checks.

### Assembly preservation

PA29's user assembly remains opaque through optimization. Preserve declared
memory/state effects, evaluated operands, ties, early writes, live values and
all outgoing/addressed control-flow edges. Do not reinterpret instruction
strings as arithmetic or infer undeclared effects. Module assembly and
assembly functions may write the globals that are their operands, and those
kept for text that names them. No function body shows these writes: see
`632-assembly-writes-globals`. A block does not keep the function around it
from going inline: each copy runs its own block, with the same operands and
effects (`tests/o1/636-a-helper-around-assembly`). Give it the same price on
WebAssembly (`tests/regression/o1/745-wasm-helper-around-assembly`). PA34's normal
`test-assembly` lane reuses the PA29 native/roundtrip controls at O3 after both
optimizer milestones, with independent result files for parallel reports.

### Optional typed library lane

`make test-lowir-library` runs the O1–O3 optimized library checks outside
the normal report. See [the library contract](../host-objects/lowir-library.md).
