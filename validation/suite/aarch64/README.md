# CPPGM Programming Assignment 39 — AArch64 Linux and Apple Silicon backends

Implement the little-endian Armv8-A targets in the existing compiler after PA34 and PA37. The Linux profile has 64-bit pointers and long, 32-bit int, unsigned plain char and 32-bit unsigned wchar_t, binary128 long double, and 16-byte stack alignment. Use the Linux AAPCS64 calling convention and AAELF64 relocatable objects. On Linux, x18 is a temporary register unless `-ffixed-x18` or `-fsanitize=shadow-call-stack` reserves it. Use a distinct target profile (`aarch64` in version-one LowIR) selected before parsing. Keep architecture-specific instructions and their encoder under `dev/src/aarch64/`. The frontend and optimizer pass typed data directly to the selector. [AAPCS64](https://github.com/ARM-software/abi-aa/blob/main/aapcs64/aapcs64.rst) · [AAELF64](https://github.com/ARM-software/abi-aa/blob/main/aaelf64/aaelf64.rst)

### Work through the assignment

1. Select the target before parsing and give it its own data layout and LowIR
   target name. Start with leaf integer functions, then add branches, loads,
   stores and parallel copies on control-flow edges. Run the target and
   control fixtures as you work.
2. Make a caller compiled by your compiler work with a callee compiled by
   Clang, then reverse the roles. Work through the ABI fixtures for register
   and stack arguments, homogeneous floating records, variadic calls and
   indirect results. Add floating-point and NEON operations and check the
   signed and unsigned cases.
   A `_Float16` travels in a vector register too, and a record of one to
   four of them is homogeneous. Its LowIR is an object with the shape
   `f16x<count>`, and each member moves as two bytes. A record of five is
   not homogeneous and takes general registers. Select `fcvt` for the runtime
   conversions `__extendhfsf2`, `__truncsfhf2` and `__truncdfhf2`: libgcc
   does not define them for Arm.
   LowIR's vector operations have the meaning of the SSE instructions of
   their names, and several take a sequence of NEON instructions. A count of
   `psllw` and its relatives can exceed the lane, where `sshl` reads only its
   low byte. `pshufb` ignores three bits of an index that `tbl` does not: clear
   them, except in a constant that has none (`700-constant-tables`).
   `cmpps` has unordered predicates, and no NEON instruction gathers the
   sign bits for `pmovmskb`. Compute into a register that no operand still
   needs: the result can have the register of either one.
   A 16-byte atomic operation is a loop around an exclusive pair. `ldxp`
   alone does not read sixteen bytes in one access: the read counts only when
   the `stxp` after it succeeds. A load, and a comparison that fails,
   therefore store back what they read. Six scratch registers do not hold the
   address, two pairs of operands, the loaded pair and the status, so keep the
   desired value of a comparison in vector registers.
   Use the Linux container alignment for unnamed bit-fields, including
   the natural alignment of zero-width fields in packed records. On both
   Arm targets, a nonzero unnamed integer bit-field makes an otherwise
   floating-point union nonhomogeneous.
3. Extend PA25 and PA26's link and object support to both Arm targets. Run
   the link fixtures, then the hosted runtime fixtures for exceptions,
   cleanups, and thread-local storage.
4. Run the quality lane at the optimized levels. Apply PA33's shared LowIR
   optimizations before selection and reuse PA34's liveness and spill
   analyses where the target permits. Inspect the emitted code to find extra
   loads, spills and moves.

Complete the assignment by passing the PA39 suite, including mixed-object
and LowIR round-trip checks. The x86 Linux tools below can run the cross suite
and check both file formats. Run the native replay on Apple Silicon when you
have access to it.

### Required linking milestone

PA25 introduced `cppgm -c`, multiple translation units, symbol resolution, relocations and executable link mode. PA26 introduced objects a host linker can consume. PA39 extends both contracts to Arm. Use the same symbol-resolution and section-layout machinery across native targets. Implement the Arm instruction fixups, entry conventions and file formats in the target backend. [PA25 assignment boundary](../objects-and-linking/README.md#assignment-boundary) · [PA26 object contract](../exception-unwinding/README.md#output-format)

| Deliverable | How the assignment checks it |
| --- | --- |
| Resolve source, object and archive inputs. Select needed archive members, resolve cross-unit calls and data, and report undefined, duplicate and incompatible inputs. | Link mixed-producer objects in both directions, include an archive with an unused member, and exercise each diagnostic. |
| Write a Linux ELF executable and an Apple Silicon Mach-O executable in process. Honor each format's address, page, relocation and entry-point rules. Build macOS load commands, rebasing information and the ad-hoc code signature. | Inspect both images independently, run Linux images on Arm, verify every Mach-O code-signing page hash on x86 and run the signed image under dyld on Apple Silicon. |
| Produce objects that the platform toolchain can link against its system libraries. | Use LLD or Apple's linker as an independent consumer and exercise hosted exceptions and thread-local storage. |

An ELF object’s undefined symbols describe its remaining imports. Inspect the symbol
table after optimization to check that an eliminated call leaves no undefined
entry and that references to other translation units still link.

Use the platform linker for hosted programs that link against system libraries.
On Linux, advertise the GNU attribute syntax so glibc leaves `__attribute__`
available when a C header precedes the C++ headers. ABI tags must survive that
include order so separately compiled callers and definitions agree. Supply
the signed and unsigned fixed-width type predefines for the target's data
model, including the limits and integer-constant spellings used by
`<stdint.h>`. GCC's `<limits.h>` reads `__SCHAR_WIDTH__` and
`__LONG_LONG_WIDTH__` for the C23 width macros. Clang's resource header
uses `__CHAR_BIT__` and `__LLONG_WIDTH__`. On Darwin, the exact 64-bit type is `long long` and the
maximum-width type is `long`. In GNU dialects, also define
`__GLIBCXX_TYPE_INT_N_0` as `__int128` and `__GLIBCXX_BITSIZE_INT_N_0` as 128,
as GCC does; libstdc++ reads them to treat `__int128` as an integer type. Unwind
ranges describe the code in each object even when another shared library
exports a function under the same name. A position-independent object with
public functions must link into a shared library. The platform linker also
checks that read-only objects containing addresses can be relocated before
their storage is protected. This includes an object in a section that the
program names: make that section writable.

Without an option for position-independent code, an object for Linux still has to
fit a [program that can move](tests/link/600-movable-program.t), as `cc` links one by
default. Take the addresses of what the object only declares from the global
offset table: GNU `ld` refuses to give such a program the distance to a shared
library's data or functions. With `-fno-pic` or `-fno-pie` no table is needed.
Test both forms of a weak ELF import. Its address is null when the linker
finds no definition and names the linked definition when one is present.

### Compile and run

```sh
cppgm --target=aarch64-linux-gnu -O2 -c sum.cpp -o sum.o
cppgm --internal-link --target=aarch64-linux-gnu sum.o main.o -o program
qemu-aarch64 -cpu cortex-a53 ./program
cppgm --target=aarch64-linux-gnu -S -emit-lowir -O2 main.cpp -o main.lowir
lowir2native --target=aarch64-linux-gnu main.lowir -o main
```

### AArch64 Linux assembly listings

Implement `cppgm --target=aarch64-linux-gnu -S` with ELF labels, section
directives and relocations that an independent assembler can resolve.
For PA29 assembly, select register and memory operands from the typed packet,
honor local register bindings and declared clobbers, and preserve each
`asm goto` destination. Assembly directives can use integer operands whose
value follows from a mask. Computed goto and static tables of label addresses
also work in ordinary `-c` output.

```sh
cppgm --target=aarch64-linux-gnu -O2 -S control.cpp -o control.s
clang --target=aarch64-linux-gnu -c control.s -o control.o
make -C pa39 check TEST=tests/control/300-inline-assembly-listing.t
make -C pa39 check TEST=tests/control/300-computed-goto.t
```

Freestanding C code can use `-mgeneral-regs-only` to suppress vectorization and
keep compiler-generated aggregate copies in general registers. Explicit SIMD
translation units use the regular AArch64 profile.

### Integrated AArch64 Linux assembly

Compile the supplied `.S` input directly to ELF with the integrated assembler.
Reuse PA29's macro, symbol and section rules. Preserve `#` as an immediate
prefix. Where a statement could begin it begins a comment instead, up to the end
of the line: at a line's start, and behind a label, a `;` or a block comment.
`300-assembly-comments` has one in each of these places, in a `.S` file, a
file-scope declaration and an inline statement. Anywhere else `# text` is an
error, unlike on x86-64. Emit four bytes for `.word`, two for `.hword` and eight
for `.xword` and `.dword`. `.inst` writes an instruction by its number.
`300-data-directives` has all of them. Support the register aliases, scalar and
SIMD instructions, local branches, external calls and address relocations in the
control. Any assembler that observes those rules can supply the separately
compiled caller or callee.

Use the same assembler for file-scope and inline instructions in `-c` output. Keep macros
defined by an earlier file-scope declaration available to the inline
statement. Preserve branches across multi-instruction statements, numbered
local labels, and `asm goto` destinations. If an inline statement emits data
in a different section, place the data there and resume code emission in the
original section. Keep replacement instructions in subsection 1 outside
the function's fall-through code. Resolve the lengths in its data record
from the labels that delimit each instruction sequence. Resolve backward
label distances when a macro uses them for a repetition count or condition.
Check both source input and the serialized LowIR packet.

Assemble the floating-point and Advanced SIMD instructions from a table.
Read all operands of a line first. An arrangement such as `4s` gives the
element size and the lane count, `s0` is a scalar of that size and `v0.s[1]`
is a lane. A row then needs a name, the relation between its operands, the
encoding with its variable fields zero, and the element sizes it takes. Most
instructions share a few relations: all operands alike, a result of twice or
half the width (a name that ends in `2` takes the upper half of the narrow
register), a lane as the last source, or a shift count. A name can have
several rows. `sqshl` shifts by a register or a constant, and `fcvtzs` writes
a vector register or a general one. Half precision has encodings of its own.
Refuse a line that no row takes, and an instruction whose extension neither
`.arch` nor `.arch_extension` names.

Most other instructions fit a second table, whose rows list their operands:
a `w` or `x` register, one that may be `sp`, a pair of widths where `x` sets a
bit, a constant with its size and place, or an address with the offsets it
takes. `ldapr`, `smax` and others have a row for each form. Names that both
tables have, such as `abs` and `umull`, go by the first operand. An address
register that the instruction updates needs its change recorded when it is
`sp`, as for `stp`. Name the system registers and the operations of `dc`,
`tlbi` and `at` in tables of their own, and take `s3_3_c14_c0_2` for a
register without a name.

The two instruction controls have every form with its expected word.
Disassemble random words with an independent tool and assemble the text again
to find what they miss.

An inline operand in a vector register (`w`) has the size of its type. Load
and store a `_Float16` as two bytes, since a wider store overwrites what is
next to it. An integer or a pointer comes from a general register, and a
floating-point constant has no address to load it from.

A register variable can name any register except `x29` and `sp`. Save the ones
that a callee preserves, as you do for a clobber. When it names a register that
your own address computations and moves use, keep the operand somewhere else
until all inputs are ready, and take the outputs out of these registers before
you store the first one. This includes the register in which you note the
label that an `asm goto` leaves by.

A naked function has the code of its statements and nothing else, in the
section, group and binding of any other function. Accept `.cfi_*` directives
in module and naked assembly. DWARF numbers `x0` to `x30` as 0 to 30, `sp` as
31 and `v0` as 64. At a function's entry the frame is at `sp` and the return
address in `x30`, so state both in the CIE. A rule applies from the
instruction after its directive.

```sh
make -C pa39 check TEST=tests/control/300-integrated-assembly.t
make -C pa39 check TEST=tests/control/300-integrated-inline.t
make -C pa39 check TEST=tests/control/300-general-instructions.t
make -C pa39 check TEST=tests/control/300-vector-instructions.t
make -C pa39 check TEST=tests/control/300-assembly-vector-operands.t
make -C pa39 check TEST=tests/control/300-assembly-fixed-registers.t
make -C pa39 check TEST=tests/control/300-naked-functions.t
make -C pa39 check TEST=tests/control/300-naked-function-unwinding.t
```

The LowIR [unwinding invocation property](../assembly/assembly.md#unwinding-invocations)
also applies to AArch64 ELF and arm64 Mach-O. The hosted control calls an
independently compiled C++ thrower directly and through a register. Its
landing pads restore the stack at both call depths. The Linux suite runs
the control at each optimization level. The same fixture enters the Apple
SDK replay with the Mach-O objects.

```sh
make -C pa39 check TEST=tests/runtime/600-inline-unwind.t
```

Write one `.eh_frame` section for each Linux object. Give it a common entry
(CIE) for functions with a personality routine and another for the rest. Each
function's entry (FDE) refers to one of them by its distance. With
`--gc-sections`, GNU `ld` treats one `.eh_frame` section of an object as unwind
data and any other as ordinary data. Every function that ordinary data refers
to stays in the program, along with everything that the function calls. Leave the
section out of the group of an inline function: the linker drops the entry of
a function whose group it discards.

```sh
make -C pa39 check TEST=tests/link/600-one-frame-section.t
```

### Size optimization and source LTO

Both Arm targets support the experimental `-Oz` size profile and full source LTO.
For full LTO, pass consecutive source files to `cppgm -flto=full` (or `-flto`).
Each file has its own preprocessor and file-local names. The optimizer sees
their definitions together and can inline across file boundaries. Objects and
archives before or after that source group participate in ordinary linking.
Keep a strong override of a weak definition in a separate object.

```sh
cppgm --target=aarch64-linux-gnu -Oz -flto main.cpp work.cpp -o program
cppgm --target=arm64-apple-macos11 -Oz -flto=full -c main.cpp work.cpp -o combined.o
```

The second command produces an arm64 Mach-O object that Apple’s SDK linker can
consume. The corresponding Linux command produces an AArch64 ELF object.
`-fno-lto` restores separate compilation. `-Oz` also applies to single-source
and serialized LowIR inputs.

### Build for Apple Silicon

Use `--target=arm64-apple-macos11` for the macOS 11 deployment profile. Its LowIR spelling is `arm64_macos`. The compiler selects the Apple calling convention and emits 64-bit arm64 Mach-O objects directly. Darwin has signed plain char and wchar_t, 8-byte long double, packed fixed stack arguments and a pointer va_list. On the stack, fixed scalar arguments and homogeneous floating records keep their natural sizes. A direct record in the general register class takes one or two whole eight-byte slots. The caller extends narrow register arguments to 32 bits. The x18 register is reserved, and non-leaf functions maintain a frame record in x29. The target supports GOT-relative PIC and Darwin thread-local variable descriptors. [Apple ARM64 ABI](https://developer.apple.com/documentation/xcode/writing-arm64-code-for-apple-platforms)

```sh
cppgm --target=arm64-apple-macos11 -O2 -c sum.cpp -o sum.o
cppgm --target=arm64-apple-macos11 main.cpp sum.o -o program
# Hosted libraries on a Mac, using the SDK toolchain
cppgm --target=arm64-apple-macos11 -O2 -c main.cpp -o main.o
xcrun clang++ -arch arm64 -mmacosx-version-min=11.0 main.o sum.o -o hosted-program
```

The course link accepts self-contained source and object inputs. Compile hosted translation units with `-c`, then use Apple’s SDK linker for libc++, exceptions and pthreads. On Linux, LLVM’s Mach-O LLD can independently link the self-contained fixtures. The selected output runs natively on Apple Silicon. You can build the compiler on x86-64 or AArch64 Linux and select the Apple target explicitly.

```sh
# On x86 Linux, build and hash the macOS interoperability objects.
perl scripts/replay_arm64_macos.pl build obj/pa39-macho
# On an Apple Silicon Mac with the same directory and the Xcode tools.
perl scripts/replay_arm64_macos.pl replay obj/pa39-macho
```

The cross test executes SDK-free fixtures at their linked Mach-O addresses under a small Linux entry stub. Native replay links the exact objects against Apple's SDK, checks the signatures and runs the executables under dyld, including pthread and C++ exception fixtures.

### Test from x86 Linux

Install Clang, LLD, LLVM's object tools and the Linux user emulator
`qemu-aarch64`. These are enough for the freestanding integer and control
fixtures. For the hosted and binary128 fixtures, also install the AArch64
libc, libstdc++ and libgcc cross-development packages. For example, on
Ubuntu 26.04 use the following packages.

```sh
sudo apt install clang-22 lld-22 llvm-22 qemu-user \
  libgcc-14-dev-arm64-cross libstdc++-14-dev-arm64-cross libc6-dev-arm64-cross
```

From the repository root, run the full opt-in suite, the quality lane, or
one fixture.

```sh
make test-pa39
make -C pa39 test-quality
make -C pa39 check TEST=tests/control/300-mixed-loop.t
```

Set `CPPGM_AARCH64_CLANG`, `CPPGM_AARCH64_LLD`,
`CPPGM_AARCH64_OBJDUMP`, `CPPGM_AARCH64_READOBJ`, `CPPGM_AARCH64_AR`
and `CPPGM_AARCH64_QEMU` when the tools use suffixed names or live outside
your PATH. Set `CPPGM_AARCH64_SDK_ROOT` if your cross SDK is installed
outside the standard Debian layout under `/`. Use
`CPPGM_AARCH64_BUILTINS` to select its libgcc archive.

The checker builds at O0 through O3, inspects object files, checks the LowIR
round trip and runs the linked programs under QEMU. For mixed-object fixtures
it exchanges the caller and callee with Clang. LLD provides an independent
consumer of the same ELF objects.

A pointer to a member function is two words aligned to eight bytes. On
Linux it can start in an odd-numbered argument register. When passed on
the stack, including through `...` on Apple Silicon, it starts at the
next eight-byte-aligned slot. A true `__int128` keeps its 16-byte
alignment. The member-function-pointer ABI fixture checks fixed,
stacked and variadic arguments across both compilers.

Without optimization, still leave out a calculation whose result nothing
reads, and in turn what only it used. Rust programs name constants and
foreign statics that they never use, and a reference to an undefined symbol
would keep them from linking. Keep volatile loads.

### Code quality

Use the Arm quality lane as you used PA34's native backend quality tests.
See [PA34](../machine-optimization/README.md).
The tests check results and cap instruction count, memory traffic, stack
accesses or code size for selected functions. Choose your instruction
sequence and register assignments to meet those budgets.

- Keep leaf arithmetic and vector values in registers. Check that moves
  between register banks are needed and that spilled floating values can
  be loaded directly into floating-point registers.
- For division by a constant, compare the hardware divider with a widening
  multiply and a shift. Check signed rounding and the cost of loading the
  constants. A remainder can reuse the quotient. A word divided by 7 needs a
  factor of 33 bits, which `UMULL` cannot take. Shift that factor up to 64 bits,
  and `UMULH` gives the quotient. It reads the whole register, so clear the upper
  half of the dividend first: nothing says that it is zero.
- Two words often travel as one 128-bit integer. The Rust frontend passes a
  slice, a string or an `Option<usize>` this way: it widens both words,
  shifts one by 64 bits and joins them, and the receiver shifts and truncates
  the value again. Find out which values are only two known words, let every
  reader take the words from their own registers, and leave out the code
  that joined them. A call, a return or a store takes two words; a phi still
  needs the whole value. The result of a call may have to change places in
  `x0` and `x1`. A function that reads the length of a string and passes the
  string on names only one of the words, and one that just passes it on names
  none. Give the other word a name as well, or the value goes through memory
  (`700-one-half-and-the-whole`).
- Arithmetic on two words leaves its result in two registers, too. `ADDS` and
  `ADC` add 128-bit numbers, `CMP` and `SBCS` compare them: a borrow out of both
  words says that the first number is less. For "greater", exchange the two.
  `UMULH` or `SMULH` and `MUL` make the halves of a product of two widened words,
  and `MADD` adds the products with the high words. An instruction that
  writes the first half must leave alone what the second one reads. A constant
  factor takes up to four instructions. Both products need it in a register, so
  build it once and before a loop (`700-arithmetic-in-two-words`).
- A shift of a 128-bit integer by a constant needs no test of the count.
  `EXTR` moves the bits that cross from one word to the other. From 64 on,
  one word of the operand decides both words of the result.
- One instruction can often do the work of two. Go over the finished code, where
  the registers are known, and look at neighbours
  (`700-one-pass-over-the-code`): a test after an `AND` is an `ANDS`, a sum with
  a register that was cut to 32 bits can cut it itself, and `CMP` and `CSET`
  after one another leave values that a later one repeats. Find out first
  which registers and flags are still read afterwards. The width of a value is
  needed, too: what is known to be below 256 needs no `UXTB`, and a byte minus
  a constant may stay uncut if the test after it comes out the same.
  Ask each reader how much it takes: a `CLZ` of 64 bits reads the upper half that
  a comparison of 32 bits ignores (`700-the-other-half-of-a-register`).
  A store of a byte reads eight bits of its number and all of its index, which
  may be the same register (`700-a-value-at-its-own-index`).
  An instruction that one reader took in stays if another one reads its result
  (`700-a-shift-with-two-readers`).
  What is known about a width holds at the target of a jump as well, if every way
  there agrees. And an access adds an index by itself, however far above the sum
  was computed (`700-an-address-from-two-registers`).
- An element of 12 or 24 bytes is `2^a + 1` times a power of two. One `ADD` with a
  shift makes the first factor, and the access scales by the second
  (`700-shift-add-and-neg-joins`). For other sizes `UMADDL` takes an index of 32
  bits without extending it first. A negated operand makes a `SUB` of an `ADD` and
  an `MSUB` of a `MADD`.
- The instruction that computes a value can also set the flags for the test after
  it, even if the value is read later (`700-flag-alu-and-post-index`). After `ADDS`
  and `SUBS` ask only whether the result is zero: the sign of a result that
  overflowed is not the one of the exact sum. A test of the sign alone is a `TBZ` of
  the top bit. A pointer that moves right before or after an access can move in it.
- Look at a chain of tests as a whole (`700-one-test-after-another`). `CCMP` leaves
  the flags of the known answer if an earlier test decided it, so the outcomes of
  `&` and `|` need no registers. Move reads of memory above the first comparison.
  An outcome that something else reads has to become a number (`read_twice`).
  A jump to a test that the way there has decided can go on to where the test leads
  (`700-internal-entry-and-threading`, `take` in `700-one-way-back`).
- A jump to a short test costs one instruction more than the test itself. Repeat the
  test where the way is taken often, with its branch towards the usual side
  (`700-loop-exit-moves-before-branch`). Ways back to the head of a loop that hand on
  the same values can meet first and move them in one place (`700-one-way-back`).
  Where code runs rarely, do the opposite: ways that end alike, such as calls of
  the same function that doesn't return, need their last instructions only once
  (`700-frame-sharing-and-tail-merging`).
- A register that holds a constant still holds it when the next instruction asks for
  the same one (`700-numbers-that-are-there`). Forget it where a jump leads in.
- A constant for a vector register need not pass through a general one. `MOVI`
  makes one whose bytes are all equal, or are each 0 or 255, and a product
  with `0x0101010101010101` is a `DUP` if the other factor is a byte
  (`700-bytes-in-every-lane`).
- LowIR fills all lanes of a vector in steps, as SSE does: a word goes to the
  lowest lane, and shuffles copy it. `DUP` does that at once, and `MOVI` or `MVNI`
  makes the constants that have one byte in each lane beside zeros or ones
  (`700-constants-in-every-lane`). Lanes that are known one by one are such a
  constant, too, if the halves agree.
- The high half of a product of two words is one `UMULH`. A program that has no
  128-bit integers puts it together from four products
  (`700-products-of-two-words`). A constant factor below 2³² leaves two of them.
- `x29` can hold a value like `x19` to `x28` where the function needs no frame
  pointer and assembly doesn't name it (`700-eleven-values`). On Apple's
  systems it always leads to the caller's frame.
- The address of a result arrives in `x8`. A function that calls nothing can use it
  there, and an address that is only made for a call can be made there
  (`700-the-address-of-a-result`).
- A value that is live across a call need not have a register that calls keep.
  Compare what it costs to store and load it around each call, by how often the
  call runs, with a home in the frame. In a large function, look at all of the
  calls (`700-rare-calls-of-a-large-function`). Calls keep only the lower half of
  `v8` to `v15`, so a whole vector always needs such a home
  (`700-cold-simd-and-scratch-x17`).
- An address in the frame or of a variable, or a small number, needs no home at all
  when the registers run out. Build it again where it is read
  (`700-build-it-again`).
- Look at both sides of a call if the function is internal and nothing takes its
  address. The callers can promise that narrow arguments are extended, and the entry
  need not do it again (`700-internal-entry-and-threading`).
- A call that ends a function is a jump, on each way through it, also where the ways
  meet in one return (`700-a-call-ends-one-way`).
- A call of `cppgm_builtin_trap` is no call for the machine. `BRK` does its work,
  needs no link register and changes no other
  (`700-a-trap-takes-no-frame`).
- An assembly statement gets its operands and its clobbers from the registers
  that calls change. Only what is live at the statement has to stay out of them
  (`700-values-around-assembly`). A loop that ends before it can use them all.
- `STP` and `LDP` move two neighbours of the frame. Give two values that go to
  the stack together, or come back together, neighbouring slots. Arguments
  arrive in registers next to each other: store them from there
  (`700-arguments-that-wait`). An atomic operation elsewhere in the function forbids
  a pair only if it orders the accesses (`700-pairs-beside-atomics`).
- A relaxed load or store of up to eight bytes is a plain `LDR` or `STR`, so give it
  the offset of a field, an index or the low bits of a page like any other access
  (`700-relaxed-accesses`). Two fields can still be a pair (`length`). But if two
  relaxed loads may read the same place, the later one must not see an older value
  than the earlier one: do not move it ahead (`watched`).
- `LDP` and `STP` of two vector registers move 32 bytes. Copies up to 256 bytes need no
  loop, and a loop should move more than one pair each round (`700-larger-copies`).
- A copy of 24 bytes is a vector and a word. Two vectors that overlap take as many
  instructions, but a field that is read back out of both stores has to wait for
  them (`700-copies-without-overlap`).
- A floating-point constant that several operations use has to reach a vector
  register once (`700-one-constant-in-one-register`).
- A loop that counts the bytes that pass a test needs wide lanes only for the
  sum. Keep the marks in bytes, add neighbors with two `uaddlp`, and add those
  sums to the two halves of the count with `uadalp`. No lane can overflow this
  way. `uabd` gives the distance of unsigned bytes, whose sum is the same
  operation. After the loop, one `addp` adds both halves
  (`700-counts-of-bytes`).
- `uadalp` and `sadalp` also add words in pairs to lanes of 32 bits, and those to
  lanes of 64 bits. In LowIR such a step extends both halves of a register and adds
  them. Recognize the whole chain, and check that nothing else reads the halves
  (`700-neighbors-in-wider-lanes`).
- `smull` and `umull` multiply the lower halves of two registers and give lanes of
  twice the width, and `smull2` and `umull2` the upper halves. In LowIR this is an
  extension of each half and a multiplication. `smlal` and its relatives also add
  the products (`700-products-in-wider-lanes`).
- Two registers that lie in a row are one `ldp` if both addresses are one register
  plus a constant. So let later rounds of a wide loop count from the address of the
  first one, not from a new index (`700-rounds-in-a-row`).
- LowIR puts the lanes of a register together as SSE does: a shuffle brings the other
  half down, one operation joins both, and so on until one lane is left. `ADDV`,
  `SMAXV`, `SMINV`, `UMAXV` and `UMINV` read all lanes at once
  (`700-all-lanes-at-once`). Recognize the whole chain, and look at who reads the
  result: the other lanes of your register are zero, and those of the chain are not.
  `EXT` and `REV64` are the shuffles where no such instruction exists. A few more
  orders of four words take one instruction (`700-words-in-another-order`).
- `BSL`, `BIT` and `BIF` take each bit from one of two registers, and do the work of
  two `and`, an inversion and an `or`. They overwrite the mask, the second value or the
  first one. Choose by the register that the result belongs in (`chosen`).
- Which fields go together in a pair shows only when all accesses are known. Six
  loads are three pairs, whichever of them the source reads first: begin with the
  lowest one. Registers decide as well. If the first value has been read before the
  second one is loaded, both may get the same register, so put the loads next to
  each other before you assign registers, but not across a write
  (`700-fields-in-pairs`).
- Two objects of the frame that are never needed at the same time can have the same
  place (`700-frame-sharing-and-tail-merging`). Find out first where the address of
  each one goes: a call writes its result into one while the other is still read.
- For adjacent array accesses, see whether a value from one iteration can
  serve the next. Check the zero-trip path and an update through an aliased
  pointer before relying on a loop-carried value.
- Preserve signed zero and unordered comparisons when choosing scalar or
  vector floating-point instructions. Compare mixed-object results before
  measuring speed.
- For nested loops over contiguous floating-point arrays, check whether the
  inner loop has independent lanes before expanding its iterations. Where
  the arrays can overlap, preserve the order in which each value is read
  and updated.
- For loops with separate integer and floating-point exit tests, check
  which values cross the backedge and which each exit uses. Changing the
  loop layout can remove copies while preserving the order of the tests.
- For a loop that updates a pointer used by cleanup code, check what the
  cleanup reads when an exception is thrown before and after the update.
- For a scalar floating-point multiply followed by an add, `-ffp-contract=fast`
  permits rounding the result once on either Arm target. `-ffast-math` also
  grants this permission. Use `-ffp-contract=off` when the intermediate rounding
  matters. Compare source and LowIR object builds with the same contraction
  option on the `cppgm -c` command.

Use the quality lane on x86 while developing. Use Arm hardware for
wall-clock performance comparisons.

### Replay on Arm

To save the exact guests that passed on the cross host:

```sh
CPPGM_AARCH64_ARTIFACTS="$PWD/obj/pa39-guests" make test-pa39
```

Copy that directory to Linux AArch64 and run
`perl scripts/replay_aarch64.pl obj/pa39-guests`. Each manifest records the
SHA-256, exit status, optimization level, producers and linker. Native replay
checks the digest and status for every recorded execution.

### Writing a fixture

Use PA37's backend fixture layout. The main source is `NAME.t`, additional
translation units sit beside it as `NAME.t.1`, `NAME.t.2`, and the target
sidecar is `NAME.arm-expect`. Like PA37's `.wasm-expect`, it names the units
to compile, any compiler flags, and the observable result of running the program.
For example, the Apple calling-convention control uses the following fields.

```json
{
  "source": true,
  "target": "arm64-apple-macos11",
  "units": ["400-apple-calling-convention.t.1"],
  "llvm_interop": true,
  "commands": [{"exit": 39, "stdout": ""}]
}
```

`llvm_interop` exchanges independently compiled objects with Clang in both
directions. Each command may also specify `args`. Use PA37’s `reference_assembly` for an independent assembly unit,
`archive_units` for archive linking, and `reject_link` for an expected link failure.
`absent_symbols` lists names that must be absent from the Linux ELF symbol table.
`section_counts` gives the number of sections that an ELF object has of a name.
The `quality.levels` and `quality.functions` fields publish the bounds for each
named function; Clang's code for the fixture meets them too. `quality.own_functions`
holds bounds for your compiler's code alone, where the rule is not one Clang follows. Keep expected output and exit status in the sidecar. Run one fixture with
`make check TEST=tests/abi/400-apple-calling-convention.t` in `pa39/`.
