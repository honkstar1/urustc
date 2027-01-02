## CPPGM Programming Assignment 34 (`lowir2native -O*`)

### Overview

Improve the native code produced from LowIR while preserving program behavior,
the ABI, unwinding and debug information. PA33 optimizes LowIR; PA34 optimizes
its translation to machine instructions. Reuse this backend in both
`lowir2native` and the `cppgm` object and executable paths.

Complete PA24 and PA33 first. Continue working in `dev/lowir2native.cpp` and
your shared backend under `dev/src/`. The assignment wrapper points there.
The supplied `mir_model.h` and register definitions are the MIR vocabulary:
they provide the shared spellings; the MIR's containers are yours.
[Design notes](design-notes.md) suggest a starting approach.

### Required behavior

Support these forms at each of `-O1`, `-O2` and `-O3`:

```sh
lowir2native -O1 -o <program> <lowirfile>...
lowir2native -O1 --dump-machine-ir <mirfile> <lowirfile>...
lowir2native -O1 --dump-machine-ir <mirfile> -o <program> <lowirfile>...
```

`-O0` remains the PA24 baseline. `--help` and `-h` exit successfully;
`--target <target>` retains its PA24 meaning. Reuse the PA8 LowIR language,
including entry-role and other explicit metadata.

- **O1:** meet the bounds for local cleanup (redundant copies, argument
  setup, address calculations, unnecessary jumps) and for instruction
  selection. The O1 fixtures leave no instruction for these, so they are
  required: a load with one reader folded into that reader (`test`, `cmp`,
  `imul` or an ALU instruction with a memory operand); a load, one operation
  and a store of the same location as one memory-destination instruction,
  written `add.i8 [rdi], 1` (one instruction, one memory operand); a mask
  that keeps one byte, word or doubleword of a load as a narrower load or
  test; a returned value computed in the result register, a sum by an
  address calculation; a zero or sign test that reuses the flags of the
  arithmetic before it; adjacent zero stores combined; an `i128` that is
  only assembled from or split into 64-bit words kept in two registers;
  identical switch arms emitted once.
- **O2:** also meet the bounds for values live across blocks and calls,
  loop register use and frame size, in functions with and without
  exception regions.
- **O3:** handle PA33's O3 output through the optimized native backend.
  A separate O3 machine pass is not required if your O2 backend meets the bar.

Pass order, register allocation and instruction selection are your choices.
If your existing backend already meets a bound, no extra pass is needed for
that case. Completion depends on the output, not on adding named optimizations.
Higher optimization levels must preserve the correctness established by
previous assignments. In `cppgm`, apply PA33's LowIR optimization before
native lowering at the requested level.

Preserve both inputs of a floating-point select until it computes the
chosen value, including when a dying input shares the result register or
the result is spilled.

Loop fixtures combine invariant inputs, changing phi values and paths that
finish an iteration early. Meet their frame-access and size bounds while
preserving every path, including partial and empty iterations. Keep explicit
branch predictions effective when choosing registers and arranging blocks.
A direct call of a function stated `cold=yes` (PA33's GNU `cold`) is such a
prediction: its block is as rare as one that reaches a `return=noreturn`
call. A cold function itself is optimized for size, and an optimized ELF
object may place it in `.text.unlikely`, as GCC and Clang do.

An `unreachable` continuation can justify removing switch arms or range checks
that serve only impossible inputs. Preserve defined defaults and their effects,
including a non-returning call before an unreachable terminator.

In `501-sign-tests` at O3, `classify` checks for zero and then tests
the high bit of the same word. A single comparison can supply both
decisions. Verify which flags reach the branch on every incoming edge.
In `byte` the high bit of the low byte can differ from the sign bit of
the full word. In `changed` the second decision uses a call result.
Check those cases even if you choose a different instruction sequence.

In `502-scaled-return` at O3, compute the sum in `scaled` and the
in-range arm of `checked` without a separate multiply. A scaled
address calculation can include the addition. Check what remains
live at the return, even if several paths share that return. In
`save`, the volatile store must still receive the scaled value.
The driver also checks a sum that wraps at 32 bits.

In `503-loop-arithmetic` at O3, shorten the chain of dependent
operations in `hash`. Express the product by 31 using a shift and
subtraction, preserving 32-bit wrapping. In `step`, extract a byte
and rotate the updated value without copying the accumulator back
and forth inside the loop. In `save`, extract the low halfword in
one instruction while keeping the original input for the store.
The unrotated sum in `both` must still be available after the rotate.

In `504-next-field`, a sequence of field tests updates one counter.
At O3, let a successful update continue directly to a test of the next
field. A short test can appear on both paths. Keep the load after the
update on the hit path. The driver passes a counter that aliases the
second field and checks that it sees the newly written value.

In `505-masked-select`, combine the mask and zero comparison into a
flag test for the conditional move. At O3, `if_clear` can test memory
directly even with an independent add between the mask and compare.
In `if_set` keep the unmasked input available. In `before` the two
pointers can be equal, so use the value read before the store.

In `506-live-comparison`, a comparison feeds both a branch and a
store. At O3, keep the byte for the store and branch on the original
flags. In `wide`, keep the whole register equal to zero or one. In
`different`, the two comparisons can disagree. Preserve the first
decision and write only the low bit of the raw input byte.

In `507-boolean-values`, reuse the comparison byte in `classify` to
compute the return value with one scaled address calculation. In
`mark`, clearing the destination before the comparison avoids a
dependency on its previous contents. In `tested` the comparison
still needs the result of `inc`, so keep that register intact.

In `508-constant-zero-runs`, coalesce indexed constant zero stores in
`indexed_zeros` and wide (>64-byte) zero store runs in `wide_zeros`
into a single `zero_bytes` operation at O3. Keep the volatile stores in
`volatile_zeros` separate.

In `509-bitmask-zext-and-imm64`, omit redundant zero-extensions after
`bsf` (`ctz_zext`), `pmovmskb` (`pmovmskb_zext`), and masked 32-bit
shifts (`masked_u32_shl`) at O3, and reuse identical 64-bit scratch
immediates within a basic block (`swar_imm64`).

In `510-home-and-lea-folding`, preserve home-reload facts across
non-volatile vector/bit operations (`home_across_xmm`) and fuse scaled
`lea` + `add` (`lea_add_fold`) at O3, while keeping volatile vector
accesses (`volatile_fmov_keeps_reload`) and live `lea` results
(`live_lea_kept`) intact.

In `511-cold-call-shrink-wrap`, keep hot floating returns
(`fast_ret_cold_call`) and direct tail calls (`fast_tail_cold_call`)
frameless in host objects when only cold calls require stack alignment,
while keeping an unconditional entry call (`hot_entry_call`) framed.

In `512-occupancy-spill-priority`, weight live-range spill priority by
register occupancy at O3 so tight loop state stays in registers over
long-span outer reads (`tight_loop_over_outer_reads`).

In `513-cross-block-lea-and-subfield-frame-sharing`, fold indexed `lea`
operands whose result is dead at block exit (`cross_block_lea_store`) and
share non-overlapping frame objects accessed through sub-field and ALU
memory operands (`subfield_frame_share`) at O3, while preserving live addresses
(`live_cross_block_lea`), overlapping partial-write lifetimes
(`overlapping_subfield_kept`), and shifted `copyobj` source/destination
objects (`copybytes_subfield_offset_kept`).

In `514-hold-wide-int-literals`, keep non-imm32 64-bit integer literals
materialized via `copy` in registers at O3 (`hold_wide_pair`) instead of
aliasing them back into repeated ALU immediates, while still folding small
32-bit-encodable literals (`small_imm_still_folded`).

In `517-sum-as-second-operand` at O3, the running value of a loop is the
second operand of the addition. Give the sum that operand's register, for
numbers and for vectors, so that nothing is moved for the next round. This
holds only for operations whose operands can be swapped (`turns`), and only
if the old value is not needed after the operation (`trace`).

In `518-test-for-the-least-value` at O3, 64-bit integers are compared for
equality with -2^63. Only this value overflows when 1 is subtracted: compare
with 1 and use the overflow flag, for a jump, a kept answer and a conditional
move, and also where the value is in memory. The constant then needs neither
a register nor its ten bytes of code. An order still needs it (`order`).

In `519-several-counters-one-test` at O3, a loop steps three values and tests
whether one of them is zero. The step of that value sets the flags the test
needs, but the steps behind it set them too. Put it last: then `copied` needs
no comparison. In `shown` the new value is used in the middle, so the step
stays where it is, and in `ordered` the flags of the step and the sign of the
result differ when the step overflows.

In `520-fused-multiply-add` at O3, each fused multiply-add is one instruction
of the forms `vfmadd213` and `vfmadd231`. One writes its result over a factor
and the other over the addend. Take the one whose operand is no longer needed,
so that neither `sum_of_products` nor `polynomial` copies a register. The
processor may lack these instructions, so `where_available` must compute its
unchanging product behind the branch that says it has them.

In `521-far-switch-table` and `522-far-switch-bit-test` at O3, the case values
of a switch lie close together but far from zero, as the tags of an enum do
that are stored in the unused values of a length. No comparison has room for
such a value. Subtract the first one from the selector: the difference wraps,
and the values outside are above the last distance as unsigned numbers. A
jump table or a bit test then works as it does for values near zero, with one
range test. In `ends` the two values are the least and the greatest one and
have no small distance.

In `529-switch-over-every-value` at O3, the default of a switch is unreachable,
so the selector is always one of the case values. A jump table needs no range
test then. Where comparisons are shorter than a table, the last case needs none
of its own (`three`). In `beside` and `wide` other values do occur.

In `535-a-table-with-an-entry-for-every-value` at O3, the default is reachable,
but the selector is known to be small: its load or its parameter says what it is
[less than](../lowir/lowir.md#instruction-facts), or a mask keeps three bits. Let
the table start at 0 and end at that limit, with the default's address where no
case is, and read it without a range test. In `far` such a table would be mostly
defaults, so it keeps the test. In `cut` the limit is not that of the selector,
which is only the low byte of the limited value.

In `536-a-shift-in-memory` at O3, a shift by a constant is the one operation
between a load and a store of the same place. SHL, SHR and SAR can have their
destination in memory, in every width. Where a narrow part of a wider value is
stored, a shift to the right brings in bits that lie above that part, so it
stays in a register (`from_above`).

In `537-a-number-in-the-lowest-lane` at O3, `fromf32` and `fromf64` promise that
the other lanes are zero. MOVSS and MOVSD clear them when they load from memory,
but not when they copy a register. So a number that is loaded needs one
instruction, and one in a register has to be cleared first (`given`). Leave that
out if only the lower half of the result is read in the end (`paired`).

In `538-a-register-for-the-whole-way` at O3, an instruction overwrites a number,
and its result lives longer. If another value has the register by then, the
result has to be computed elsewhere, after a copy. When you choose the register
of the number, follow it to its only reader and that one's result, and avoid the
registers that the result cannot have.

In `539-a-copy-that-every-way-has-made` at O3, a copy is not needed if each way
into its block still has the value in that register. Count all the ways: each
entry of a jump table is one, and so are falling through and a handler. If you
miss one, you drop a copy that it needs (`after`). What you know of a way that
comes from further down, as in a loop, is nothing yet.

In `523-register-assembly` at O3, all operands of the assembly blocks are in
registers. Put each input into the register that its constraint names, as one
parallel move, and store each result from its register straight to its place.
Neither function then uses its frame. A block with a memory operand, or with
a result whose address lies in a register that the block writes, may still
copy its operands to the frame.

A parallel move needs a register of its own when two inputs change places. A
block can name that register too, as `536-assembly-inputs-in-a-cycle` does
with `r10`: its input must not be in place before the cycle is broken. Move it
behind all others, and keep the copies in the frame when one of the others
overwrites the register that it comes from.

In `524-assembly-result-slots` at O3, the results go to local variables. The
address of a frame slot that a block writes to needs no register, as at a
store, so it cannot be in one of the block's own. `turned` then has no slot
left, and the loop of `fold` stores and reads at most one.

In `525-many-places-near-one-element` at O3, `mix` reads twelve numbers near
one element and needs all of them later. An address with a base and an index
keeps both in registers until its last use. Where many loads share the two,
compute their sum once and name it with a distance. In `two` there are only
two loads, and each can name the base and the index.

In `526-half-of-a-hash` at O3, a mask keeps the low 32 bits of a hash that is
used again. The copy to another register can be a 32-bit move, which clears the
upper half, so the mask needs no `and`. A mask of 33 bits does need one, as in
`one_more`.

In `527-a-counter-near-zero` at O3, a function tests a counter for zero and
takes one off it if it is not. Something that is counted down is zero once in
many calls. Without a better hint, place the block that subtracts right behind
the test, and the other one out of the way.

In `528-low-half-into-assembly` at O3, `sum` passes a `u32` state from one
assembly block to the next. A block may not rely on the upper half of a
register that holds an operand of 32 bits or less, so the state needs no
extension between two blocks. In `mix` the operand has 64 bits, and the
extension stays.

In `533-one-comparison-for-two-answers` at O3, `pick` asks two things about one
pair of numbers. SETcc, MOVZX and CMOV leave the flags alone, so the second CMP
can go, unless one of the numbers changes in between (`between`). In `other_side`
a comparison's result is negated: its register holds 0 or 1, so one XOR does it.
Test an argument of type `i1` instead, as its upper bits are unknown (`negate`).

A fixed copy of up to 256 bytes runs as a row of moves, sixteen bytes each if
nothing speaks against it. A store that has not reached the cache yet does: the
processor can hand its bytes to a later load, but only to one that reads no
more than the store wrote. A wider load waits until the store is through. So
look at the stores just before the copy that write into its source, and cut
only the pieces that read those bytes. In
`801-copy-around-recent-stores` ([`host-objects`](../host-objects/README.md)),
`fill` stores two words of four bytes and copies 128: two moves of four bytes,
then wide ones. An earlier copy into the source counts too, but its own pieces
are sixteen bytes wide, so one that reads exactly such a piece need not wait.

In `534-a-side-in-front-of-its-join` at O3, a branch skips a few instructions
that run only for negative numbers. Placed in front of the join, they fall into
it: `adjust` has no jump, and one taken branch when it skips them. Placed behind
the return, they cost two taken branches whenever they run. Without a profile, a
compiler guesses how often that is, and a negative number is a guess of three in
ten. Move such a side away only when it runs less often than one time in five.
The same holds for the second of two sides that rejoin, which the first jumps past.
Far away it is one more cache line to fetch each time it runs, and a large
program spends much of its time waiting for those.

In `536-sequential-block-zero-frame-slots` at O3, two large non-escaping slots
used sequentially in block 0 share stack frame space once the first slot's live
range ends before the second begins (`seq_entry`), while slots with overlapping
live ranges keep separate frame space (`overlap_entry`).

In `540-objects-that-a-call-gives-back` at O3, the slots are passed to calls. An
address that a call gets can be kept, so such a slot normally lives to the end of
the function (`not_given_back`). A parameter with
[`unkept=yes`](../lowir/lowir.md) promises that it is not. Then the call is an
ordinary read of the object, or a write of `object_bytes` bytes if the parameter
is an `exclusive_result`, and three arguments of 4096 bytes need one place
(`one_after_another`). An argument and the result of the same call need two. If
the call can unwind, its landing pad comes next as well as the instruction behind
it: what the landing pad reads is still needed during the call, and the result is
not written there. Slots with a larger alignment than the stack's lie in an area
of their own and share places there (`aligned`). Large values are common in Rust,
and a frame that holds each of them at its own place uses up a thread's stack.

A load of a slot that nothing in the function writes can become zero, as
uninitialized bytes may have any value. This does not hold for arguments on the
stack. They are above the frame, and the caller has written them
(`500-two-words-from-the-caller` in `tests/behavior/o1`).

In `541-words-divided-by-a-constant` at O3, unsigned words are divided by
constants. A quotient is the upper part of a product with a rounded-up
reciprocal. For a word of 32 bits that factor can need 33 bits, as for 7, 50,000
and 1,000,003. Registers of 64 bits hold it. Shift the factor up until the
quotient is the upper half of the 128-bit product, and nothing remains to be done
after `mul`. A dividend of 8 or 16 bits has a factor of at most 17, so one `imul`
with an immediate and one shift are enough. Look at what defines the dividend: a
`zext`, a mask, a shift or a load with `below` can show that it is that short.
`mul` takes one of its operands from RAX and does not care which. Load the
constant there and the dividend needs no copy.

A test of a vector, as `ptestz`, sets the flags. In `542-a-branch-on-a-vector-test`
the loop of `first_set` only branches on its answer: jump on the flags and leave
out the SETcc and MOVZX that would make a number of it. Do so only if the branch
is the one reader. `remembered` also returns the answer, and `both_ways` adds it
up later.

In `530-vectors-of-32-bytes` (`tests/o1`) and `531-32-bytes-across-a-call`
(`tests/o3`), functions with `avx2=yes` hold [`v256`](../lowir/lowir.md#vectors-of-32-bytes)
values. In such a function encode every vector instruction with a VEX prefix,
also those of 16 bytes: the older forms keep the upper half of their register,
and mixing the two is slow. A VEX form names its result apart from the
operands, so an operand that is read later needs no copy, and an operand in
memory needs no alignment. So fold a load into the one operation that reads
it, as `matches` in `543-vectors-read-in-place` shows (`tests/o3`). Only the
second operand can be in memory: swap the two if the operation commutes. Leave
out the operations on one lane, whose forms for memory read less than a vector.
In `many_rows` the addresses are in the frame themselves, and each needs a
general register on the way. A shift by a constant has its result where other
instructions have their first operand.

The mask of 16 bytes is a small number, but that of 32 bytes fills an `i32` and
can be negative. If you keep every `i32` sign-extended in its register, extend
this one as well, and never take it for a number of 16 bits. In
`633-mask-of-32-bytes` (`tests/behavior/o2`) its sign and its lower half are
read. A comparison with zero, `ctz`, `clz` and `popcnt` have forms for 32 bits
and need no extension.

Two values that trade their registers at a join go through a third one. Move the
whole value there: in `634-a-wide-vector-in-a-cycle` (`tests/behavior/o2`) the
register that has to be free for a `v128` holds a `v256`.

No call preserves the upper half of a register. A `v256` that is live over one
needs a home of 32 bytes in the frame. Clear the upper halves with `vzeroupper`
before a call and before a return if the function has a `v256`.

A copy or a clear of an object can use these registers as well, and the function
then has to clear the upper halves too. In `551-copies-of-32-bytes-at-once`
(`tests/behavior/o2`) each size ends with smaller steps, and the bytes behind the
object keep their value. Don't let the last step overlap the one before: a value
that a function returned is mostly copied on at once, with the same steps, and a
load that needs bytes from two stores waits until both have reached the cache.

The fact holds for one function. In `532-plain-code-after-avx` (`tests/o1`) the
function before the one with `avx2=yes` and the one after it have the same body,
and the program compares their machine code. A processor without AVX must be able
to run both, so reset what you remember of a function's encoding with the rest of
its state.

When combining scaled arithmetic with an address calculation, preserve the
operation width, wrapped bits, live intermediate values and any observed flags.
Include both the base and index when considering reuse at a scalar load;
values still needed after that load must remain available.

`test` computes a mask only for the flags. In `545-masks-far-from-their-branch`
(`tests/o3`) other instructions stand between the mask and the only branch that
reads it (`far`, `loaded`), so make the test at the branch and keep the number
until then. A 32-bit `and` clears the upper half of its register: its zero flag
also answers a test of the whole word (`other_block`), but its sign flag does not.

A locked addition sets the flags like any other. An atomic operation returns the
number it found, and a counter that must not overflow asks for the sign of that
number. In `400-the-number-before-an-atomic-increment` (`tests/regression/o1`), no
register is needed for it: the number was negative exactly if the sum, had it room,
is at most zero (`share`, `fresh`). That is the condition `le`, which reads the
overflow flag as well, so the greatest number, whose sum wraps, gets the right
answer. An addition of two doesn't tell the sign (`pair`).

The same holds for counters that are not shared, and for more than the sign: `old + k`
sets the zero, sign and overflow flags as a comparison of `old` with `-k` does, and
`old - k` as one with `k`. In `560-the-old-value-of-a-counter` (`tests/o3`), the step
in memory decides the branch for both, and neither value needs a register. A bound
that is one off gives the neighboring condition (`above`), and an unsigned order
against the middle of the range is a test of the sign. Keep the comparison where the
flags don't answer it: for another bound (`other_bound`), for an unsigned order, which
reads the carry that `inc` leaves alone (`unsigned_order`), and for a step by the
least value, which has no negative (`least_step`). Nothing that sets flags may stand
in between (`two_counters`).

Large objects are copied with vectors. In `546-a-large-object-in-the-frame`
(`tests/o3`), start every object of 256 bytes or more at a multiple of sixteen,
even if its type only asks for eight. This takes at most eight bytes of the
frame, and a vector of sixteen bytes then never crosses a cache line.

In `547-rows-that-may-be-empty` (`tests/o3`), the header of the outer loop passes
the inner one if a row has no words. In the order of the source, such a row takes
two jumps: one to the blocks that go on to the next row, and one from there back to
the header. Place these blocks (`empty`) in front of the header, so that they fall
into it. The loop is then entered by a jump. That pays for a loop around another
one, but it makes short loops slower, so leave those as they are.

`rotate_left` of a library is two shifts whose counts add up to the width, with
a mask on each so that neither count reaches it. In `550-rotate-by-a-variable`
(`tests/o3`) each of these becomes one rotate, at every width. A processor takes
the count of a rotate modulo the width, so the masks, the subtraction and the
conversion of the count go as well. Load a count of one byte as one byte
(`count_in_memory`). The two shifts of a narrow value are another matter: they
are done in 32 bits, where a count of 9 moves each bit out of a byte
(`count_past_the_byte`), so look for the mask before you rotate one. Keep the
shifts where the counts add up to less (`one_short`), where they are added
instead of joined (`sum`) and where they move two values (`two_words`).

A count of bits is one instruction on a processor that has it. In
`552-counts-of-bits` (`tests/behavior/o2`) `popcount`, `tzcnt` and `lzcnt` get every
kind of operand, among them the zero, for which the last two answer 32 or 64. So
don't add the `xor` that `clz` has after `bsr`, and don't assume in a comparison
that the answer is below the width (`is_zero`).

The prefix for 16 bits makes the constant of an instruction shorter, and many
processors stop decoding for some cycles when they find one that does. In
`544-longer-comparisons-of-16-bits` (`tests/o3`) the numbers were loaded, so they
fill their registers and can be compared in 32 bits (`below`, `masked`,
`signed`). Leave the comparison alone if you do not know the upper bits
(`parameter`), or if it takes a number with a sign that was loaded without one
(`wrapped`).

A register that still holds a literal can supply it again, in a comparison, a
select or a store. Check that nothing wrote the register on the way, a call
included, and that the register holds every bit that the new reader needs. The
driver cases `330-reuse-compare-constant` and `360-reuse-register-literal` check
the values.

Ordinary integer memory updates can use different signed views of the same
width. Preserve the stored low bits, separately used old values, Boolean
normalization and every volatile or intervening memory observation.

An extension can be redundant when the next calculation reads only the narrow
bits and writes the full result. Preserve extensions needed by wider readers,
address operands or operations that can leave the destination unchanged.

The MIR dump uses PA24's text format and describes the same instructions and
ABI/frame facts that produce the executable. When both outputs are requested,
they must come from the same optimized program. Keep call argument uses,
stack arguments, variadic and no-return annotations, exception boundaries,
callee-saved register information and indexed-address operands accurate after
rewriting instructions.

Fail with a nonzero status for missing inputs or output options, missing option
arguments, unreadable or invalid LowIR, an unsupported target, an unwritable
output, or failed code generation/linking. Exact diagnostic wording and output
files left after failure are not prescribed.

### How output is checked

Every native fixture checks compilation status and the generated program's
stdout and exit status. Correct output is required regardless of optimization
level or allocation strategy.
Blocks that emit no instructions can share an address. Alignment and branch-size
changes must preserve all their control-flow targets; no particular padding or
branch encoding is required.

A one-past pointer can still reach its array through valid backward arithmetic.
Preserve the array's contents and lifetime when such a pointer crosses a call
or a block boundary; storage optimizations must account for those uses too.

A call that a function returns from can be a jump that gives the frame back
first. Keep the call when its callee may still reach a local, whatever register
the local's address is formed from. An over-aligned local often has a base
register of its own, but it lies in the same frame.

Where `x.ref.expect` exists, the MIR must satisfy its predicates. They bound
quantities such as instruction count, blocks, calls, memory operands and frame
size, and state focused requirements for effects such as volatile accesses
and exception operations. The numbers in the sidecar are the actual limits;
you do not need to reproduce the reference registers, offsets, instruction
order or block layout. A missing expectation means execution alone is checked.
The predicates count mnemonics as the PA24 dump spells them (`load.*` and
`store.*` for memory accesses, `eh_push` and `eh_pop` for regions, an
implicit prologue; see PA24's machine-IR text).
Bounds count MIR lines. Three lines stand for more than one machine
instruction and count as one: `jump_table` (the table load and the indirect
jump), `zero_bytes` and `copy_bytes` (their moves or string operation), and
`ret` of a register other than the result register (a copy, then the
return). A sidecar that needs an integer or pointer result already in `rax`
says `none(/^ret\s+(?!rax\b)\S/)`. `mem` counts every bracketed operand: the
address of a `lea`, a call's `[args=...]` facts and a `jump_table` list as
well as memory accesses.
The `.ref.mir` and `.ref.cmir` files are examples, not optimized-output oracles.

These bounds are a deterministic, lightweight code-quality bar; fewer static
instructions do not always mean faster code. `make test-kernels` adds a
dynamic bar: the four kernels built from `../pa36/kernels/`
(`accessor-distinct` and `accessor-alias` at `-O2`, `lookup` and
`exceptions` at `-O3`), compiled by `cppgm` and by the host GCC at the
kernel's level (`-std=c++11 -O<level> -g0`) and linked against one GCC-built
driver, each execute at most 1.50 times GCC's instructions, counted with
Cachegrind (which this check requires). They exercise an accessor chain around a call
in a loop, a hash lookup, and loop state carried across calls and a `try`
region, so the optimizer's inlining and the allocator's register use,
inside exception regions included, are measured here rather than deferred.
PA35 builds the compiler with itself, so this code becomes the compiler's
own speed; PA36 tightens the same kernels to 1.30.

The same target also runs PA33's six original kernel families from
`../pa33/tests/kernels/`: bounded search, aliased/disjoint field updates,
narrow arithmetic, state crossing a cold call, conditionally updated
floating state and adjacent updates with an invariant factor. They pass through
the complete optimized compiler and use the same host-built driver and scalar
oracle. Their `.quality` files publish the native instruction-ratio limits.
A scalar solution meets each limit; no kernel needs vector instructions.
The driver checks unspecified upper bits on a narrow incoming argument too.
These checks require Python 3, GCC and Cachegrind on Linux x86-64. On another
host both commands record a skip and exit successfully, and the dynamic bar
is not checked.

`make test-improvements` runs optional vector, memory traversal, floating
reduction and scheduling experiments, checking results and reporting work
without a speed threshold. See [the exercise guide](../lowir-optimization/improvements.md)
for inputs, correctness boundaries and reproducible timing commands.

For a failed expectation, inspect the reported predicate or run:

```sh
perl ../scripts/expect_ir.pl tests/o1/<name>.my.mir tests/o1/<name>.ref.expect
```

Debug fixtures carry `!dbg(file, line, column)` annotations. Their predicates
check source locations on surviving calls and returns without comparing the
whole instruction sequence. Removed computations may lose their locations;
combined computations may use a contributing location. Preserve meaningful
locations on surviving operations and do not invent locations from another
function or source statement.

### Full-width XMM frame accesses

A whole-register floating move uses sixteen bytes for an SSE/SSEUP value.
Frame-byte liveness must account for the upper eight bytes as well as the
lower ones, including incoming vector and binary128 argument spills. An access
to only the upper half keeps the full incoming store; ordinary integer register
widths remain unchanged.

### Testing

From this directory:

```sh
make test
make test-debuginfo
make check TEST='tests/o1/100-return-copy-coalesce.t'
```

`make test` runs the O1, O2 and O3 MIR and behavior buckets, the
self-checking C++ programs under `tests/driver/` and `make test-kernels`.
The driver programs must exit zero and write no stdout at all three levels,
when built directly, through PA25 compiler objects (`.obj`), and through PA26
native objects (`.o`) linked with `CPPGM_HOST_CXX`, and through the compiler's
LowIR output passed to the student's `lowir2native`. This also checks that
the two tools agree on the LowIR boundary. The programs check language and
lifetime behavior; they do not require diagnostic counters or a particular
backend design.

`make test-debuginfo` runs `tests/debuginfo/o1`, `o2` and `o3`. It also compiles every
input with and without [names for debuggers](../lowir/lowir.md#unit-and-function-names), each
function in a section of its own, and compares the object files without their debug
sections. Variables of such a unit don't keep their storage. If you let two objects of the
frame share their place or remove the frame, drop the variables that were there. Both targets
must pass. Finish with `make test-report-through-pa34` from the repository root
before continuing to PA35's self-host ladder. See
[Testing and references](../TESTING_AND_REFERENCES.md) for test selection.

The numbered buckets group backend features. `tests/o1`, `o2` and `o3` check
code-quality bounds as well as execution; `tests/behavior/` adds correctness
cases and applies bounds only where an expectation is supplied.

### Further improvements

On x86-64 Linux, try `make test-leaf-placement` to check the O3 host object
for `600-short-leaves`. A 24-byte leaf starting at offset 16 crosses a
32-byte instruction window. The same code at offset 32 fits in one window.
Compare the placement of `layout` with its much shorter neighbors. Check
the cost in padding before increasing alignment. This check is optional.

`make test-leaf-registers` checks the O3 host object for
`625-a-leaf-without-saved-registers`. If your code generator keeps registers for
itself, the allocator cannot give them to values, and `mixed` saves two others.
Look at the finished code of a function that calls nothing. If none of its
instructions needs a register of the generator, rename the saved registers to
those and drop the frame. A constant of 64 bits needs one (`with_constant`), and
`crowded` has more values than there are registers. This check is optional.

On the same host, `make test-buffer-reset` checks the O3 disassembly of
`reset` in `600-buffer-reset` for repeated vector clears. Four buffer headers
have the same two zero fields, separated by stores of a nonzero value.
Can you reuse a single zero across the integer stores? Compare with
`split`, where a call on one incoming path can overwrite the register.
The disassembly check is optional. The driver test checks both paths.

After meeting the supplied bounds, compare repeated work in your optimized
MIR with measured native execution. Useful investigations include keeping
narrow values unextended until a reader needs the upper bits, sharing a
dying operand's register, avoiding reloads around rare calls, selecting a
high product or a constant divide economically, and placing dependent
floating operations so independent ones can start. PA33's vector output
uses the existing PA30 LowIR vocabulary; accepting and correctly lowering
that output is separate from choosing to vectorize scalar input yourself.

Under register pressure, compare frequently used loop state with values
retained for later readers. Use counts alone can favor a long live range
that displaces several shorter ones. Include register occupancy in that
tradeoff, and measure scalar and vector spill costs separately.

When combining scaled arithmetic with an address calculation, preserve the
operation width, wrapped bits, live intermediate values and any observed flags.
A scalar field may already be contained in an incoming object register.
Compare extracting its bytes with materializing and reloading the object.
Prove byte coverage, signedness and carrier lifetime; preserve observable
memory accesses and flags, and keep a fallback for unsupported boundaries.
Count the work added as well as the memory work removed: an extraction can
cost more than a load when the object and its frame still need storage.

Check results at the ABI boundary as well as inside a function: incoming
upper bits, caller clobbers, phi transfers, exceptional exits and frame
alignment all matter. Measure instruction counts for redundant work and
time for latency and layout changes. Preserve a behavior test for each
counterexample. Neither the course reference dump nor a speed comparison
requires a particular instruction, register allocation or block order.

One incoming value can feed several phi results on the same edge. Those
results can later be live together. Use the copies as register preferences
and still check interference between the results.

Include data-dependent loops with several back edges in layout experiments.
Check that padding and branch shortening preserve behavior after linking;
compare runtime across changes to preceding code as well as instruction counts.

### Scope

PA34 does not require a new LowIR optimizer, source-language changes,
interprocedural machine optimization, instruction scheduling or vectorization.
What it requires is meeting the supplied predicates and kernel limits while
preserving earlier contracts. They reward keeping values in registers over
their whole live ranges, across calls (in callee-saved registers), around
loops and through exception regions, more than local rewrites of a
conservative frame form; a liveness-based allocator over the PA24 machine IR
is the direct way to meet them, and the one later work keeps improving.

### Assembly preservation

PA29's user assembly remains opaque through optimization. Preserve declared
memory/state effects, evaluated operands, ties, early writes, live values and
all outgoing/addressed control-flow edges. Do not reinterpret instruction
strings as arithmetic or infer undeclared effects. PA34's normal
`test-assembly` lane reuses the PA29 native/roundtrip controls at O3 after both
optimizer milestones, with independent result files for parallel reports.
