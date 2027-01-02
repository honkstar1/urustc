## CPPGM Programming Assignment 29 (integrated assembly)

### Overview

Extend `cppgm`, `lowir` and the native backend with a shared assembly boundary.
C++ source describes operands and effects; another language frontend can supply
that same contract directly as LowIR. Generate native instructions and object
fixups with your own encoder.

This required milestone covers operands, local control flow, raw functions
and module assembly before hosted compatibility. All source assembly uses this
shared path. The broader extensions at the end remain outside the required profile.

### Prerequisites and starter kit

Complete the native and host ABI work through PA28. Optimizers are later
lessons and are not prerequisites. Reuse your existing implementation in
`dev/` and `dev/src/`; add reusable sources to `dev/frontend_source_sets.mk`.

The starter kit supplies:

- [the assembly boundary](assembly.md), extending PA8's LowIR format;
- [`asm_model.h`](../dev/src/asm_model.h): frontend-neutral operand, constraint, register-view
  and effect vocabulary;
- [`x86_asm_model.h`](../dev/src/x86_asm_model.h): initial x86 instruction-form vocabulary and
  encoding facts;
- `pa29/Makefile`, fixtures under `tests/spec/`, `tests/source/` and `tests/reject/`, and
  `scripts/check_inline_assembly.pl` with host-built native observers.

These headers provide a starting vocabulary. Your containers, parsing,
allocation policy and encoding implementation are your choice. Implement the
compiler in `dev/`; preserve the supplied fixtures and observers.

### Command-line contract

```sh
lowir -o canonical.lowir program.lowir
cppgm -O0 -c source.cpp -o source.o
cppgm -O0 -c program.lowir -o program.o
```

Source and direct LowIR use the same required path, producing host-linkable
x86-64 objects at `-O0`. Later optimizer lessons repeat the preservation
checks at `-O3`. The initial execution
hosts are Linux and Intel macOS; qualify their object formats separately.

### Assignment boundary

The current subset covers GNU basic/extended statements with register, memory
and integer-immediate or symbol operands, GPR and vector register domains, alternative columns,
matching constraints, early writes, read/write operands, flag outputs and
declared register clobbers. Support `m`/`o` memory constraints, `i`/`n`
constants, `g` mixed locations and the integer ranges in `x86_asm_model.h`.
Letters within a constraint alternative describe a union; select one alternative
column jointly across every operand. A commutative pair may exchange its captured
inputs to satisfy the joint constraints, preserving each value and storage
identity. Overlapping pairs are invalid. GNU immediate constraints see the
operand's machine-mode bits, including sign extension of narrow constants.
GNU `i` accepts link-time symbol addresses; `n` requires a numeric constant.
When a pointer operand in a register [names a symbol](tests/spec/200-symbol-register-input.t),
load the symbol's address into that register.
Transport symbol identities and byte addends through LowIR. Support
RIP-relative addresses with numeric or symbol displacements, GOT-relative addresses and direct symbol
calls. Preserve declared stack effects and ABI alignment at assembly calls;
the producer must declare all registers and machine state its call can change.
Output places include scalar/vector lvalues and bit-fields. Capture each
selected place once, then assign register results in operand order, preserving
neighboring bits and volatile accesses. Constraints requiring a bit-field's
memory address are impossible and must fail. GNU `x` lists the initial 16 vector registers; `v` includes vector registers
0..31. Register classes select the physical bank: scalar floating values can travel through GPRs, and scalar
integer values through XMM registers, preserving their bits.
Preserve named operands, supported width modifiers, volatility and memory/state
effects through the [documented LowIR records](assembly.md).
Evaluate each memory address once. A register alternative may load from that
captured address; a memory alternative names its storage directly. Do not add an
unrequested read of an output-only memory operand.
With the x86-64 kernel code model, spell a memory operand for a fixed static
address as a RIP-relative reference to its symbol with the byte addend. This
keeps the instruction width stable for code that records it in assembly.
An x86-64 local `register` declaration with an `asm` register name binds
that variable's extended-assembly operand to the named general or vector register.
Select a compatible constraint column and preserve matching operands.
Normal code may allocate the variable's value in any storage.
All inputs of a statement arrive at once: when two of them
[change places](tests/source/200-exchanged-inputs.t), the register that a
compiler uses in between may be the one that a third input names.

The C++ adapter accepts GNU `vector_size` payload types and `target` annotations
needed by the supplied assembly operands, plus `naked` and its incompatible
annotation diagnostics. These provide type/entry contracts here; general
vendor vector arithmetic, intrinsic headers and forced-inline profitability
remain PA30 consumers. Object visibility follows PA27's symbol contract.
Other frontends can supply the same operand widths directly through LowIR.

Support the initial integer/SSE forms described by the supplied encoding facts,
in Intel and AT&T syntax, including their register widths and addressing forms.
Include returns, push/pop, local/symbol/indirect calls and jumps,
unary arithmetic, shifts/rotates, `test`, multiply forms and
`xadd`/`cmpxchg`. Include conditional moves and byte condition results, bit
scans/counts, byte reversal, bit tests/updates, double shifts and wide
compare/exchange. Sign/zero-extension moves have distinct source and destination
widths, including their AT&T names; reject invalid high-byte/REX combinations.
Feature-dependent native observations must check the host CPU before execution.
Preserve scalar SSE move bits and memory widths, including NaN payloads.
Support legacy scalar arithmetic with an XMM destination and an XMM or
scalar memory source, and packed square root with a full-width source.
Distinguish scalar-double `movsd` and `cmpsd` from their 32-bit string forms. In both
dialects, a string instruction may [spell out its implicit operands](tests/source/200-vector-numbers-and-strings.t).
Check them: the SI address of a source, which may have a segment, the DI address
of a destination, which has none but ES, the accumulator, and DX for ports.
Conversions between vectors and integers take their width from a suffix or an
operand, and `cmpltps` is `cmpps` with a number. Immediate moves preserve flags;
explicit `movabs` accepts numeric and typed symbol addresses, including addends.
Relocatable symbol operands use the encoding's field width. Preserve the
distinction between sign-extended 32-bit immediates and displacements and
32-bit fields that are used without sign extension.
Nonreturning packets have no outputs and use an explicit `unreachable`
continuation in LowIR. Validate `lock` against a lockable memory destination and
repeat prefixes against string instructions. Implicit register operands and
their clobbers remain the producer's responsibility.
In Intel syntax an address is a sum that may be written in
[several parts](tests/source/200-module-intel-addresses.t): a displacement of
numbers and a symbol, then any number of bracketed groups whose terms add up.
`-8[rdi]`, `[rdi][-8]` and `[rdi - 8]` are the same address. Registers stand
only inside brackets. A symbol without brackets names the memory at its address,
as does a number behind a segment; `offset symbol` is the address itself, and may
be a term of an address too. The width stands before the segment, as in
`qword ptr fs:[0]`. In [these sums](tests/source/200-module-intel-expressions.t)
`*`, `/` and `mod` bind most closely, then `+` and `-`, the shifts `shl` and `shr`,
`and`, `xor` and `or`: `1 + 2 << 3` is 24. `[rdi].8` is another way to write
`[rdi + 8]`.

An instruction holds the address of a symbol as a signed 32-bit number, so
`mov rax, offset symbol` has seven bytes. Only `movabs` writes all 64 bits.
[A place at a distance from a label](tests/source/200-inline-code-distances.t), such
as `1f+4(%rip)`, keeps that distance when the label is resolved within the template.
The place `.` in AT&T syntax is the start of its instruction; Intel syntax has none.

A jump to a label of the same template takes [two bytes](tests/source/200-inline-jump-lengths.t)
if its distance fits into one, and more if not. The distance depends on the lengths of
the jumps between, so an encoder starts with short jumps and encodes again with a long
one for each that did not reach. A jump never shrinks again, so this ends. In module
assembly a jump may keep its long form when another directive lies between.

Some operands [choose another encoding](tests/source/200-module-operand-forms.t).
`movabs` between the accumulator and memory writes the address in 64 bits, and `mov`
does so for a number that 32 signed bits cannot hold. No [other register](tests/reject/100-wide-address-accumulator.t)
has this form. A `nop` with an operand only gets longer. `fword ptr` is a far pointer,
an offset of 32 bits and a segment, and `retf` returns from its call. `loop`, `jrcxz`
and `jecxz` have a distance of one byte, to a symbol as to a label. `data16`,
`addr32`, `rex64` and `notrack` are bytes that stand before any instruction.
Use the width of the address registers to select 32-bit or 64-bit addressing.
Support explicit control, debug and segment register transfers, descriptor-table
operations, port I/O, state save/restore and non-temporal memory forms. Inspect privileged
instructions in the object; execute only the user-mode paths in test drivers.
Load the x87 control word with `fldcw` and store control and status words
with `fnstcw` and `fnstsw`. The status form also accepts `%ax`. Support all
instructions of the x87 unit in both dialects: constants and functions of
`ST(0)`, arithmetic with a register, a real number or an integer in memory,
comparisons, conditional moves, decimal numbers and the saved environment.
`finit`, `fclex`, `fstcw`, `fstsw`, `fstenv` and `fsave` wait first. The wait
is an instruction of its own, so its byte `0x9b` stands before an address-size
or segment prefix of the store. In AT&T syntax, `s` and `l` are 32 and 64 bits
of a real number but 16 and 32 of an integer, and subtractions and divisions
that write another register than `ST(0)` have each other's Intel names.
Non-temporal forms include the scalar SSE4a stores and VEX or EVEX
`vmovntdqa` loads. These loads require memory and have no write mask.
The VEX form tables in `x86_asm_model.h` add XMM/YMM moves, packed and scalar
arithmetic, comparisons, shuffles, variable/immediate shifts, lane
insertion/extraction, broadcasts, mask extraction and fused arithmetic.
Support the immediate forms of `vpermilps` and `vpermilpd` within each
128-bit lane. For `vcvtdq2ps`, the source and destination have equal width.
For `vcvtph2ps`, read four or eight half-precision values from an XMM
register or from 64 or 128 bits of memory, according to the destination.
Preserve scalar memory widths and merged upper lanes. Explicit XMM/YMM views must agree
with the form; reject mixed widths, oversized control bytes and legacy prefixes
before VEX. Support `vzeroupper` and `vzeroall`. Native observers check CPU support
before executing feature-dependent forms. Use `obj<32xalign>` or `obj<64xalign>` storage for 256/512-bit operand payloads
and YMM/ZMM register alternatives in registers 0..31. Capture every input byte before setting assembly registers and
every output byte before assigning output places. Preserve XMM/YMM aliases,
ties, early writes, volatile places and over-aligned local storage. This adds
assembly transfers, not a general wide-vector call ABI.

The scalar FMA4 forms `vfmaddss` and `vfmaddsd` take a destination and
three sources. The second multiplier or the addend may be in memory.
Encode the other source in the high nibble of the trailing byte and select
the VEX.W value that preserves the source order.

Within a packet, support absolute integer expressions in immediate operands,
AT&T displacements, and numeric `.byte`/`.short`/`.word`/`.long`/`.quad` data,
`.zero`/`.space`/`.skip` fills and `.p2align`/`.balign`/`.align`, including fill and
maximum-padding arguments. Preserve alignment in objects and standalone output.
Local RIP-relative addresses can refer to embedded data.

Support named and numeric local labels, forward/backward numeric references,
GNU `%=` labels, and direct `jmp`/condition-code branches within one template.
A [name in quotes](tests/source/200-module-quoted-names.t) may hold any
character, `:` and spaces too, and stands wherever a name does: as a label, in an
address and in data. The quotes are not part of it, so `"end"` and `end` are one
label.
Keep label identities distinct when optimization clones or inlines a template.
Support GNU `asm goto`, named/numeric outgoing label references, outputs on
outgoing edges and normal C++ scope-exit cleanup. Numeric label references
count a `+` output twice. Represent destinations as real LowIR control flow;
the shared boundary's exit-tag output can feed an ordinary `switch`.
Preserve over-aligned local storage across declared register clobbers.
Support GNU `__attribute__((naked))` functions in the required assembly profile. Their bodies
contain only basic asm, nested braces and empty statements; reject extended
operands and ordinary C++ statements. Combine their user source fragments so
labels can span basic statements. The assembly owns all ABI inputs, results,
stack changes and preserved registers. Emit no automatic frame or return.
Use the shared `assembly_function` contract for this and other frontends' raw
functions; callers retain ordinary typed declarations. Keep raw bodies opaque
to inlining and return/argument inference. Request initial unwind state for GNU naked functions; describe subsequent
stack and saved-register changes explicitly with the directives below.

EVEX supplements add the supplied XMM/YMM/ZMM forms and register views through
31. Preserve write masks, merge/zero behavior, supported memory broadcasts and
compressed displacement scaling. Several families have no mask encoding;
reject unsupported decorations rather than ignoring them. `kmovb/w/d/q`
transports mask values between mask registers, matching memory and GPR views.
The EVEX scalar half-precision `vmovsh` supports merging and zeroing loads
from 16-bit memory. Support packed half-precision `vaddph`, `vmulph`, `vminph`
and `vmaxph`, including broadcasts from 16-bit memory. `vextractf64x4`
extracts a 256-bit half from a ZMM register into a YMM register or memory.
`vpbroadcastw` can also broadcast the low word of a 32-bit general register.
Use EVEX for `vpdpbusd` at all three vector widths. Accumulate each group
of four unsigned bytes times signed bytes into a 32-bit lane. The last
source can be a vector, full-width memory or a broadcast of four bytes
from memory. Support merging and zeroing masks on the destination.
For `vcmpps`, a vector result selects VEX and a mask result selects EVEX.
The mask form takes its width from the first vector source and accepts a
write mask without zeroing. So do the other comparisons.

The other instructions of AVX-512 differ in
[few operand layouts](tests/source/200-mask-vector-encodings.t): permutations
and blends have three vectors, `vcompressps` and `vpmovqb` can write memory,
`vplzcntd` has one source, `kandnb` and `kshiftlq` have masks only. Give each
instruction its opcode, its layout, and how many bits an element and the memory
operand have, and encode them from that. A displacement that fits into one byte
counts units of the memory operand: 64 bytes for a whole ZMM register, 8 for
`vpmovqb` from one, and one element for a broadcast.

Between registers, some of them take
[a rounding mode](tests/source/200-rounding-and-gather-encodings.t) such as
`{rn-sae}`, or only `{sae}` to suppress exceptions. It follows the vectors,
before an immediate or an integer register. Its number stands where the vector
length would, so accept it only with 512 bits or with one number, and only for the
instructions that round. Gathers and scatters have an address whose index is a
vector, and they need a write mask that is not zeroing. Count the lanes of the
index and of the value: `vgatherdpd` with a ZMM result has a YMM index. The
gathers of AVX2 take a third vector in place of the mask. Reject a vector as
index everywhere else. `{vex}` and `{evex}` before a name ask for that encoding
where an instruction has both; reject one that the operands do not fit.

VEX also begins [some instructions on integers](tests/source/200-bit-field-encodings.t):
`pext`, `mulx`, `bzhi`, `blsr` and their kind. Three operands stand in
ModRM.reg, VEX.vvvv and ModRM.rm in two different orders, depending on which
source may be in memory. `blsr`, `blsi` and `blsmsk` share an opcode, which
ModRM.reg tells apart, and have their result in VEX.vvvv.

Honor declared upper-vector and opmask clobbers, preserving any live values
your allocator places there. These banks are caller-saved in the supported ABI.
Typed integer operands use GNU `k` (k0..k7) or `Yk` (k1..k7) constraints.
Preserve 8-, 16-, 32- and 64-bit payloads, ties, early writes and mask clobbers;
mask registers are separate from ordinary integer and vector registers.

LowIR selects the initial dialect; the GNU source adapter starts in AT&T.
Honor `.intel_syntax` and `.att_syntax` with `prefix`/`noprefix` register modes.
Syntax changes preserve the block's named and numeric labels. Choose one
alternative column jointly across operands. Respect register aliases
and lifetimes, preserve the host ABI, and capture outputs before assigning
possibly aliased output places in the producer's order.

Keep ordinary compiler code in typed LowIR and MIR. Parse supplied assembly once
after binding its placeholders, then emit bytes and fixups directly. Production
compilation must not invoke an external assembler or depend on an encoding
library. A compiler memory barrier must not introduce a hardware fence.

In ELF module assembly, an unadorned name can refer to a matching file-local
C-linkage function. Bind the reference to its existing local symbol and
keep the definition private to the object. A local definition referred to
solely by untyped assembly text needs `__attribute__((used))`.

### Addressed control flow

Support GNU label addresses (`&&label`) and computed goto
(`goto *pointer;`). Label values have type `void*`, denote real code in the
current function, and can initialize static dispatch tables. Preserve table
identity across calls and keep different template specializations distinct.
A computed goto skips destructors on the scopes it leaves, as GNU C++ specifies;
ordinary goto and `asm goto` retain their cleanup rules. Reject missing labels
and non-pointer destinations. Jumping into a different function is undefined.

Expose the same capability to other frontends through `code_label` and
`indirect_jump` in the [LowIR boundary](assembly.md). Keep addressed blocks alive
and preserve their entry state and code identity through optimization. Tests
observe dispatch and lifetime behavior; they do not prescribe register choices
or instruction sequences.

Dataflow optimizations must include every declared indirect destination.

For non-PIC x86-64 ELF output, `-mcmodel=kernel` allows signed 32-bit
absolute displacements for directly addressed static data. Use the section
symbol and byte addend for such references to a local dispatch table so an
object reader can identify the table and follow its label targets. Keep the
default model's RIP-relative references for position-independent output.
A value available on one incoming path need not be available at an addressed
entry reached from another path.
Addressed entries need not prevent ordinary value and storage optimizations.
When simplifying aggregate temporaries, preserve field overlap, escaping
addresses and values carried across indirect edges. Branch hints remain
advisory; incorrect hints must not change results.
Use all incoming paths when deciding whether a shared block is cold.

### Module assembly

Namespace asm uses the shared `assembly_global` boundary.
Its operands, those of an `assembly_function`, and a variable that the text may
name because the source declares it `used` can be written at any call. A pass
that looks for writers in function bodies alone would take their first values for
constants. See `300-statics-written-by-assembly`.
For a standalone native `.S` file, run the preprocessor before passing the
source to the same integrated module assembler. The driver also accepts
`-x assembler-with-cpp` to select that input language explicitly. An AT&T
immediate prefix is separate from the macro name that follows it.
Use `-` as that input to read from standard input. `-fintegrated-as`
explicitly selects the integrated assembler, and `-Wa,--version`
reports its version.
Keep module invocations ordered and preserve their symbol/section state. Emit
code, scalar data, pointer relocations, BSS, strings and alignment directly.
Support `.text`, `.data`, `.bss`, `.rodata`, `.section`, the section stack and
`.previous`; `.byte`/`.short`/`.word`/`.long`/`.quad`, `.zero`/`.space`/`.skip`,
`.ascii`/`.asciz`/`.string`, and `.p2align`/`.balign`/`.align`/`.align`. Respect target
alignment and section spelling differences. Accept `.2byte`, `.4byte` and
`.8byte` as explicit-width scalar data directives. `.octa` accepts 128-bit integer literals.
Adjacent quoted pieces in one string operand concatenate before an optional
string terminator is emitted. For ELF symbol types, also accept `STT_FUNC`,
`STT_OBJECT`, and `STT_NOTYPE`, including the space-separated
`.type symbol STT_FUNC` form. An assembly label without `.type` has ELF type
`STT_NOTYPE`. Preserve ELF merge flags `M` and `MS`
and their entry sizes, with or without allocation. A
[section name](tests/source/200-module-section-names.t) is a quoted string, or
everything up to a space or comma: `-`, `$` and `{` are ordinary characters of it. `.incbin` reads
bytes from a named file, with optional byte offset and count.
`.fill repeat, size, value` emits a repeated little-endian pattern. A
byte-sized pattern can use the same deferred repeat count as `.space`.
Each element is at most eight bytes and only its low four bytes come from
`value`.
The type after the flags is a word with `@` or `%`, or a string, as in `"progbits"`.
`init_array` and `fini_array` hold the addresses of functions that run before and after
`main`; so do the sections with these names.

The flag `G` puts a section into a [group](tests/source/200-module-section-groups.t),
whose signature follows the type and which linkers keep or drop as a whole. With the
word `comdat` they take one group of each signature from all objects, as they do for
an inline function. Sections of one name in different groups are different sections. If
no symbol has the name of the signature, a local one only carries the name. The flag
`R` keeps a section to which nothing refers.

On ELF, `@note` selects a note section. Instructions can supply byte
sequences in a file-backed data section while preserving its section flags.
When an ELF `.section` omits flags, keep an existing section's attributes.
New `.text.*`, `.data.*`, `.rodata.*` and `.bss.*` sections take the matching
standard section attributes. Other names without standard attributes start
as nonloaded data.
ELF data fields can hold a symbol address or a symbol difference. Fold a
difference within one section and use a place-relative relocation when
the subtracted address is in the data field's section.
AT&T absolute instruction immediates and base-index displacements on ELF
can also use symbol differences. Resolve them after section layout, using
the instruction address for `.` and preserving full ELF relocation addends.
These expressions can use absolute symbols defined by assembly assignments,
and accept C integer suffixes retained after preprocessing.
Numbered labels can be reused. Suffix `b` selects the preceding definition
of that number and `f` the next one, even across section changes. ELF symbol
immediates can refer to a local label in the same assembly block.
`.set`, `.equ` and `symbol = expression` accept an absolute expression or
a symbol address with an addend. A register name or an existing register
alias on the right of an assignment creates a register alias usable in an
operand or addressing tuple. A difference of defined labels in one
section is absolute and can serve as a symbol's `.size`. Scalar data
expressions can group symbol terms in parentheses. `.org` fills up to a
fixed or already defined same-section position. A space count may use
arithmetic on label differences, including forward differences in another
section. Determine the padding before finalizing symbol values, relocations,
alignment, and unwind information. Reject circular dependencies between
variable-size directives.
In an ELF x86-64 object, `.code16`, `.code16gcc`, `.code32` and `.code64`
select the encoding mode of subsequent instructions. Use the current mode's
register and address widths, including indirect control transfers and far
pointers in mixed-mode code. `.code16gcc` uses 32-bit defaults for calls,
returns and stack operations. PA40 uses the same directives in ELF32 objects.

In inline assembly, `.ascii` emits the bytes of its string operands.
`.asciz` and `.string` append a zero byte to each operand. Adjacent
quoted fragments form one operand. They can contain GNU operand
substitutions, escapes, and embedded zero bytes.

A function designator, static array or string literal can supply a symbol address to an
immediate constraint. Check constraints against the operands that will be
encoded, after any substitution or propagation.
The GNU `%a` modifier uses a register or constant as a memory address.
An x86 memory operand can carry a segment override. An instruction can also
use a GNU segment prefix such as `ds wrmsr`.
Accept whitespace between the AT&T register prefix and name, including
`% rip` after macro expansion. A symbol displacement and its constant
addend can be grouped in parentheses before the addressing tuple.
C records with a size of one, two, four, or eight bytes can use an
integer register constraint. Preserve their complete representation.

On x86-64 ELF, inline assembly can put data in other sections using the
same section directives as module assembly. References to code labels
within the template follow the final placement of the function. Preserve
the section's data, alignment, and relocations, including symbol operands
supplied by the C or C++ source. Outgoing `asm goto` operands can be used
in branches and section metadata. This form uses host object output.
The other [directives of a file](tests/source/200-inline-directives.t) work in a
template as well. `.set` names a number for the instructions after it, or gives
another name to a symbol, which another object may define; such a name disappears, and
relocations refer to the symbol itself. `.equiv` does the same but refuses
[a second definition](tests/reject/100-equiv-twice.t). `.uleb128` and `.sleb128` write
numbers in groups of seven bits. The length of one that measures code depends on the
layout, as the padding of an alignment does, and its value [must be known](tests/reject/100-leb128-undefined.t)
in the end. `.float` and `.double` write decimal fractions. `.comm` leaves zeroed
storage to the linker, which merges the requests of all objects into the largest, and
after `.local`, or as `.lcomm`, reserves it here. The offset of a template within its
section is not known while it is assembled, so an absolute `.org` is an error there.

A template refers to the labels that other templates of the file define, and its
[conditions](tests/source/200-inline-conditions.t) see them: `.ifndef` around a definition
makes many templates share one. A template is assembled before it is known which others
come first, or whether an optimizer copies or drops one. So assemble it for each answer
that its `.ifdef` directives can get, and choose when the object is put together. The
code in the function itself must be the same for all answers, since the function has
its final size by then; report an error where it is not.
For x86-64 ELF object output, a literal external name in an inline
instruction can also name a linker symbol, including a direct
`call symbol@PLT` or a RIP-relative memory operand. Resolve local labels
within the template before creating any external reference.

Preserve global/weak/local binding, hidden visibility, `.type`, `.size` and
symbol aliases with `.set`/`.equ`. Support symbol addresses and constant addends,
direct/conditional symbol branches, PLT references and calls to other objects.
An [indirect branch](tests/source/200-module-got-branches.t) through
`symbol@GOTPCREL` reads the symbol's slot of the global offset table, like any
other memory operand.
[A thread's variable](tests/source/200-module-thread-locals.t) lives in a section
with the flag `T`, named after `.tdata` or `.tbss`, and its symbol gets the type
`STT_TLS` even where it is only used. An operand names the relocation it needs:
`@tpoff` is the distance from the thread pointer and `@dtpoff` the one from the
start of the module's block, both 32-bit numbers of any address or immediate, or
64-bit ones in `movabs`. `@gottpoff`, `@tlsgd` and `@tlsld` name slots that are
reached [only relative to the instruction pointer](tests/reject/100-relocation-needs-instruction-pointer.t).
A weak definition must be replaceable even for a nearby call in its assembly
buffer. Typed symbol pieces may define or reference linker symbols without
reconstructing frontend names. Reject duplicate definitions, invalid section
state, cyclic aliases and unbounded storage requests.

The same module records work in host-linkable objects and standalone
`lowir2native` executables. Ordinary function MIR dumps do not represent module
items; reject that unsupported combination. Support `.macro`/`.endm` and `.purgem`, positional or named arguments, defaults,
`:req` and final `:vararg` parameters. Preserve quoted argument grouping and raw
variadic source, including typed symbol pieces. Macro names are case insensitive;
parameter names are case sensitive. Include nested definitions, `\@` unique
expansion numbers and `\()` parameter separators.

Support `.rept`, `.irp` and `.irpc` blocks ending in `.endr`, and `.exitm` from
the current macro or repetition. Include `.if`/`.ifne`, `.ifeq`, signed
`.ifge`/`.ifgt`/`.ifle`/`.iflt`, blank `.ifb`/`.ifnb` and string
`.ifc`/`.ifnc`/`.ifeqs`/`.ifnes` conditions, with `.elseif`, `.else` and `.endif`.
Numeric conditions and repetition counts accept absolute integer expressions,
using GNU assembler precedence and truth values. Numeric conditions also accept
register equality and inequality, comparing the full register views.
Character constants can supply integer operands or macro arguments, including
whitespace and punctuation. Honor `/* */` and `//` comments outside strings,
and `#`, which begins one anywhere in a line.
For port instructions accept GNU AT&T's parenthesized DX spelling alongside
the plain register operand. Encode `loop`, `loope` and `loopne` with a signed
byte displacement to their local target. A location-counter assignment such
as `. = label + 16` advances the current section and zero-fills the gap.
In a section laid out by these assignments, choose the short encoding for a
local `jmp` when its signed byte displacement fits the final layout. Recompute
affected branch offsets and relocations when their instruction widths change.
Expansion must have bounded
nesting, work and output size; malformed blocks and runaway recursion fail.

Namespace macro definitions are available to later inline and naked assembly.
An absolute symbol assignment can supply a macro conditional or repetition
count. A keyword argument can contain an unquoted arithmetic expression.
Capture the source environment at each statement: subsequent redefinition or
purging must not change earlier code, including deferred members, template
instances and inlined copies. Preserve typed operands and outgoing labels
through expansion. Definitions inside one inline packet remain local to it.
Symbol-dependent expressions remain an extension goal.

### Unwind descriptions

Module assembly supports `.cfi_startproc` (including `simple`) and
`.cfi_endproc`. Raw functions may instead request the shared boundary's
`initial` mode: it supplies the entry/exit unwind records, with the initial
x86-64 CFA at `rsp + 8` and the return address at `CFA - 8`. GNU naked functions
use that mode. It adds no frame instructions. The producer describes its own
stack changes and saved registers; omit explicit start/end directives in an
`initial` body.

Support CFA definition/register/offset/adjustment, saved-register offset,
relative offset and value offset, register transfers, restore/undefined/same
value, remember/restore state, return column and signal-frame directives.
CFI does not interrupt assembly-local label scope. `.cfi_escape` emits the
supplied bytes without changing the assembler's logical CFA bookkeeping, as
in GNU assembly. It permits explicit DWARF expressions and vendor extensions.
Each byte is the low part of an integer expression. A procedure that
[switches stacks](tests/source/200-module-unwind-stack-switch.t) needs one: its
caller's frame is found through a word in memory.

Preserve `.cfi_personality` and `.cfi_lsda` symbol identities and pointer
encodings, including omission (255), absolute or PC-relative 32/64-bit fields
and personality indirection. Respect the target's relocation rules; on Darwin
an indirect PC-relative personality uses its GOT slot. Native Darwin unwind tests
use personality encoding `0x9b`; direct absolute and 64-bit PC-relative
personality tests require Linux because Darwin linkers do not support them.
`.cfi_sections .eh_frame` selects the runtime-unwind section. On ELF,
`.cfi_sections .debug_frame` selects the DWARF call-frame section for debugging,
and `.cfi_sections .eh_frame, .debug_frame` emits both. Use absolute code-address
relocations and section-relative CIE references in `.debug_frame`.
Reject malformed procedure/state
nesting, impossible offsets and unsupported encodings or sections clearly.
Native tests unwind host exceptions through both module and raw frames and
observe personality and exception-data addresses.

These directives currently describe module and raw-function assembly. Combining
user CFI with an ordinary compiler-owned inline frame remains an extension goal.

### Suggested implementation order

1. Represent, validate and roundtrip templates and typed invocations.
2. Bind a pointer and a full 128-bit input for the streaming-store fixture.
3. Add outputs, ties, alternatives, early writes, flags and clobbers, checking
   aliasing and live values around the effect.
4. Extend instruction forms and addressing through the same parser and encoder.
5. Validate hand-written LowIR independently of C++ source. An external
   frontend can construct those same records.

### Testing and error handling

From the repository root:

```sh
make -C pa29 test
make -C pa29 check TEST='tests/source/200-cpuid.t'
```

These targets use the shared Perl parallel runner and comparer. Set
`CPPGM_TEST_JOBS` to limit workers. Use `test-nobuild` after building the tools
when iterating. Set both `CXX` and
`CPPGM_HOST_CXX` when selecting a host toolchain. The observer needs `objdump`
on Linux or `otool` on Intel macOS.
A `lowir-native-reject` profile first validates transport, then requires a
normal native rejection, such as an impossible clobber/operand assignment.
A `.assembly-instructions` sidecar lists requested mnemonics to inspect even
when the observer skips native execution on a CPU without the required ISA.
A fixture using absolute text addresses declares `no-pie` in its
`.assembly-link-mode` sidecar; other fixtures use the host's default link mode.

Tests check native behavior, complete value bits, guard bytes, ABI preservation,
output ordering and LowIR roundtrips. Portable source cases also run with the host
compiler. A `gnu-native` profile uses the supplied observer directly when host
compiler behavior does not provide an independent oracle; it still checks
source compilation and LowIR roundtrips at every optimization level.
On Linux, the `gnu-text` profile also reassembles `cppgm -S` output with
GNU `as` and checks that string directives survive. Allocation choices and surrounding instructions are unconstrained;
assembly instructions explicitly requested by the source must be emitted.
Reject malformed syntax, inconsistent constraints and type errors with failure.
Report unsupported native capabilities clearly. Exact diagnostic text is not
part of the contract.

Finish this milestone with `make test-report-through-pa29` before hosted compatibility; it is part of normal reports.
Later optimizer preservation checks do not add an O3 prerequisite here.

### Further extensions

Broader directives/expressions, further relocations, inline-frame unwind state and broader
x86/VEX/EVEX coverage remain extension goals. Original Rust assembly is a useful
cross-frontend consumer. These goals require additional contracts and tests;
the current suite does not establish their completion. Header vocabulary for
additional register banks or extension records does not itself add a native
requirement to the current subset.
