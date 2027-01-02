# Rust for macOS

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-macos/tests/) · [Runner](../../validation/suite/rust-course/cross.py)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

The targets `aarch64-apple-darwin` and `x86_64-apple-darwin` have processors that your
compiler knows. The system is new: another object format, another assembler, another C
library, and on Arm64 another way to pass arguments. A Mac isn't necessary. The programs run
on Linux, too.

This lesson extends [rust-aarch64](../rust-aarch64/README.md), where you gathered in one
type what the target decides. It needs a backend that writes Mach-O objects, such as
CPPGM's. No other lesson needs it, so you can do it later or not at all.

## Try it

On a Mac, install Apple's command line tools (`xcode-select --install`). Elsewhere you need
Clang and LLVM's linker, for the other processor also an emulator and a C compiler:

```sh
sudo apt install clang lld gcc-aarch64-linux-gnu qemu-user
```

Build the libraries once, then a program:

```sh
export TARGET=x86_64-apple-darwin
rustgm --target $TARGET --urustc-build-sysroot
rustgm --target $TARGET -Clinker=clang -Clink-arg=--target=$TARGET -Clink-arg=-fuse-ld=lld \
    -Clink-arg=-isysroot -Clink-arg=validation/suite/rust-course/macos hello.rs
```

The folder [`macos`](../../validation/suite/rust-course/macos/) replaces Apple's SDK: its
`.tbd` files name the functions of the C library. It also has
[`run.c`](../../validation/suite/rust-course/macos/run.c), which runs such a program on Linux. It
maps the file as `dyld` does and gives the program this computer's C library, with what
differs translated:

```sh
cc -O1 -rdynamic validation/suite/rust-course/macos/run.c -o run-macos \
    -Wl,--no-as-needed -lm -lgcc_s
./run-macos ./hello
```

If a program calls a function that `run.c` doesn't know, `MACHRUN_MISSING=1` shows its name.
On a Mac just start the program.

## What the target decides

| Question | Linux | macOS |
| --- | --- | --- |
| `target_vendor`, `target_os`, `target_env` | `unknown`, `linux`, `gnu` | `apple`, `macos`, empty |
| Files | `NAME`, `libNAME.so` | `NAME`, `libNAME.dylib` |
| Name of the C function `f` in an object | `f` | `_f` |
| `c_char` on Arm64 | `u8` | `i8` |
| `VaList` on Arm64 | 32 bytes | a pointer |
| Features on Arm64 | `neon` | also `aes`, `crc`, `dotprod`, `fp16`, `lse`, `sha3` and others of the M1 |
| Features on x86-64 | `sse2` | also `sse3`, `ssse3`, `sse4.1`, `cmpxchg16b` |
| Atomics on x86-64 | up to 64 bits | up to 128 bits |
| `x18` | a register like others | belongs to the kernel: neither you nor `asm!` may use it |
| Size of a page on Arm64 | often 4 KiB | 16 KiB |

[`target`](../../validation/suite/rust-macos/tests/spec/target/main.rs) prints most of them.
`stat`, `readdir` and some others have a second name for x86-64, such as `stat$INODE64`. The
`libc` crate knows them. A name with `$` must get through your assembler.

## Calls

On x86-64 the convention of C is that of Linux. On Arm64 Apple
[changed it](https://developer.apple.com/documentation/xcode/writing-arm64-code-for-apple-platforms):

- An argument on the stack takes its own size and alignment, not eight bytes: after
  the registers are used up, a `u8` and a `u16` need four bytes together.
- The arguments in place of `...` are all on the stack, each in eight bytes. The named ones
  are where they always are. So a call must know whether the function has `...`,
  and a `VaList` is only a pointer to the next one.
- The caller extends a small integer to 32 bits.

[`calls`](../../validation/suite/rust-macos/tests/spec/calls/main.rs) has all of it. If both
sides are your own, a mistake can cancel itself out. In
[`from-c`](../../validation/suite/rust-macos/tests/spec/from-c/main.c) Clang compiles one side.

## Sections

A section has a segment and a name, each of up to 16 bytes, and may have a type and
attributes:

```rust
#[unsafe(link_section = "__DATA,__mod_init_func,mod_init_funcs")]
static START: extern "C" fn() = start;
```

The linker decides by the type, not by the name: it calls the functions in a section of
`mod_init_funcs`, merges equal texts in one of `cstring_literals`, and reserves space for
`zerofill`. Some names have a type of their own if none is given, `__mod_init_func` for
example. A single word such as `.mine` is an error, already in the frontend.

- [`sections`](../../validation/suite/rust-macos/tests/spec/sections/main.rs) finds the
  bounds of a section by names that the linker defines, `section$start$__DATA$__entries`.
  They have no underscore in front. In Rust a name that begins with `\u{1}` is used as it is.
- [`startup`](../../validation/suite/rust-macos/tests/spec/startup/main.rs) runs functions before
  `main`, and one of a library.

## Parts of an object

An ELF linker drops whole sections. Apple's cuts a section into parts, one from each
symbol to the next, if the object has the flag `MH_SUBSECTIONS_VIA_SYMBOLS`. It drops the parts
that nothing refers to and may move the others. This saves you the many sections, but
three things go wrong easily:

- A symbol in the middle of a function cuts it in two. Give a label that you keep the flag
  `N_ALT_ENTRY`, or leave it out: the assembler drops names with `L` in front.
- A branch or a difference between two parts can't be computed by the assembler. It needs a
  relocation.
- A static with `#[used]` needs `N_NO_DEAD_STRIP`, as nothing refers to it.

In `global_asm!`, each name that other objects see begins a part of its own. Labels that only the
block uses don't.

Leave out outside names that the object doesn't use. The linker looks for each of them.

A thread-local static has a *descriptor* of three words in `__DATA,__thread_vars`: the function
`__tlv_bootstrap`, a word for `dyld`, and the first value in `__thread_data` or
`__thread_bss`. Its address in this thread is what the descriptor's first word returns for the
address of the descriptor. The function keeps all registers but the result, `x0` or `rax`
(and `rdi` is its argument). The storage comes from `malloc`, so a static in it can count on a multiple
of 16 and no more, whatever its section says.

## Assembly

`asm!` and `global_asm!` follow Apple's assembler:

| | ELF | Mach-O |
| --- | --- | --- |
| The C function `f` | `f` | `_f` |
| Label that isn't in the object | `.Lname` | `Lname` |
| Address on Arm64 | `adrp x0, f` and `:lo12:f` | `adrp x0, _f@PAGE` and `_f@PAGEOFF` |
| Address from the table | `:got:f`, `:got_lo12:f` | `_f@GOTPAGE`, `_f@GOTPAGEOFF` |
| Two statements on a line, on Arm64 | `;` | `%%`: a `;` begins a comment |
| Comment on Arm64 | `//`, or `#` where a statement begins | the same, and `;` anywhere |
| Section | `.section .rodata` | `.section __TEXT,__const`, or `.const` |
| `.type`, `.size`, `.hidden`, `.weak` | known | unknown: `.private_extern`, `.weak_definition` |

`sym` writes the name with its underscore.
Neither `;` nor `%%` means anything in a string, in a comment or in a character like `#';'`,
and in the latter two a quote begins no string.
[`assembly_comments`](../../validation/suite/rust-macos/tests/spec/assembly_comments/main.rs)
has all of these.
[`assembly`](../../validation/suite/rust-macos/tests/spec/assembly/main.rs) has functions that go
on at a label, and [`assembly_sections`](../../validation/suite/rust-macos/tests/spec/assembly_sections/main.rs)
defines data, also a thread's.

## The link

Start `cc`, unless `-C linker` names another program. It finds the SDK and the linker.

| Argument | Why |
| --- | --- |
| `-arch arm64` or `-arch x86_64` | `cc` would take the computer's own |
| `-mmacosx-version-min=11.0.0`, on x86-64 `10.12.0` | the first system that the program runs on |
| `-Wl,-dead_strip` | leaves out what nothing uses |
| `-nodefaultlibs` | the crates name their libraries, `-lSystem` among them |
| `-framework NAME` | for `#[link(kind = "framework")]` and `-l framework=NAME` |
| `-dynamiclib` with `-exported_symbols_list` | for a `cdylib` |

The variable `MACOSX_DEPLOYMENT_TARGET` names a later system. `--print deployment-target`
tells which one it is. Set `ZERO_AR_DATE=1` for the linker, so that the same input gives the
same output.

An archive has the format of BSD: a long name is `#1/20`, with the name in front of the
content, and the table of symbols is called `__.SYMDEF`. The linker wants each member at a
multiple of eight. If your metadata is a member of the archive, search for it by both kinds of names.

## Required implementation

- **Option.** `--target` takes both names, and `--print cfg`, `--print target-features` and
  `--print deployment-target` answer for them. A compiler that runs on a Mac takes that Mac
  without the option.
- **Libraries.** `--urustc-build-sysroot` with `--target` makes them.
- **Functions of `f128`.** The C library of macOS has no `powf128` and the like, but `std`
  names them. If your `std` keeps the code of a small function that nobody uses, a C program
  can't link it. Bring your own functions, as weak symbols: the precision of `f64` will do.
- **Refusals.** An unknown section type or attribute, a second type for a section, data in
  a section of zeros, a directive of ELF, `x18` as an operand. A framework is refused for
  another system.
- **Cargo.** `cargo run --target` compiles build scripts and macros for the host and the
  rest for the target.
- **Macros on a Mac.** If your compiler talks to the process of a macro through a socket,
  macOS refuses `SO_RCVTIMEO` with `EINVAL` once that process is gone. Its last message, for
  example that the macro panicked, is still there: read it.

## Grading

Run `make validation FEATURES=rust-macos`, or one program:

```sh
make -C validation/suite/rust-macos test CASE="aarch64: tests/hosted-calls.json"
```

On Linux the runner looks for `clang` with `ld64.lld` and compiles `run.c` for each
processor, for Arm64 with `aarch64-linux-gnu-gcc` and `qemu-aarch64`. On a Mac it runs the
programs for that Mac's processor. You can name other tools as for Cargo:

```sh
export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=my-clang
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="my-runner --option"
```

For each of the two targets it checks that

- the 7 programs of this lesson print what those of the pinned rustc print, with and
  without optimization
- a library for one target is refused for the other
- the linker gets the arguments above
- a C program can use a static library
- the [workspace](../../validation/suite/rust-aarch64/tests/workspace/) of rust-aarch64 runs and passes
  its tests under Cargo, and its program `loader` loads a library while a thread is running
- the programs over `std` of all earlier lessons do the same as on Linux

[`suite.json`](../../validation/suite/rust-macos/tests/suite.json) lists the programs that are left
out: they have the names, the sections or the linker options of ELF.

## Milestones

1. An object with one function that the linker accepts, and an empty `main`.
2. `core`, `alloc` and `std`, then `target`.
3. `calls` and `from-c`, on Arm64 above all.
4. `sections` and `startup`.
5. `assembly` and `assembly_sections`.
6. The programs of the earlier lessons and the workspace.

If a program crashes, link it a second time without `-Wl,-dead_strip`. If it runs then, look
for a symbol that cuts something in two, or for a use without a relocation.
