# Rust for WebAssembly

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-wasi/tests/) · [Runner](../../validation/suite/rust-course/cross.py)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

The target `wasm32-wasip1` is further from x86-64 than Arm64 was. It is not Linux, a
word has 32 bits, and there are no registers, no threads and no way to unwind. A program is
a WebAssembly module that a host such as Wasmtime runs.

This lesson extends [rust-aarch64](../rust-aarch64/README.md), where you gathered in one
type what the target decides. It needs a backend and a linker for WebAssembly, such as
CPPGM's. No other lesson needs it, so you can do it later or not at all.

The last part is about `wasm32-unknown-unknown`, for modules that run in a web page or in
another host of which [nothing is known](#without-a-system).

## Try it

You need [Wasmtime](https://wasmtime.dev) and a
[WASI SDK](https://github.com/WebAssembly/wasi-sdk), which has the C library:

```sh
perl validation/suite/scripts/install_wasm_tools.pl --prefix "$PWD/wasm-tools"
export PATH="$PWD/wasm-tools/bin:$PATH" WASI_SDK_PATH="$PWD/wasm-tools/wasi-sdk"
```

Build the libraries once, then a program:

```sh
rustgm --target wasm32-wasip1 --urustc-build-sysroot
rustgm --target wasm32-wasip1 hello.rs
wasmtime hello.wasm
```

## What the target decides

| Question | Linux | WASI |
| --- | --- | --- |
| `usize`, addresses, lengths, `c_long` | 64 bits | 32 bits |
| `target_os`, `target_env`, `target_family` | `linux`, `gnu`, `unix` | `wasi`, `p1`, `wasm` |
| The panic strategy without an option | `unwind` | `abort`, and nothing else |
| Features without an option | those of every processor | `bulk-memory`, `multivalue`, `mutable-globals`, `nontrapping-fptoint`, `reference-types`, `sign-ext` |
| A function with `#[target_feature]` | is `unsafe` to call from others | any function may call it |
| The function that the C library calls | `main(argc, argv)` | `__main_void()` |
| Where `extern "C"` functions come from | another object or library | another object, or the host |
| Crate types | all | no `dylib`, no `proc-macro` |
| Files | `NAME`, `libNAME.so` | `NAME.wasm` |

A feature belongs to the module, not to a function: a host refuses the module if it
doesn't know one of its instructions. So `is_x86_feature_detected!` has no counterpart.

Since Rust 1.101, `wide-arithmetic` is a stable name for `-C target-feature` and `cfg`.
It [only permits](../../validation/suite/rust-wasi/tests/spec/wide/main.rs) the 128-bit
additions and multiplications: results are the same without them.

## Words

Look for every 8, 64 and `u64` in your frontend that means a word. A width that is 64
by coincidence is the hardest to find, because the program works on Linux:

- `usize` arithmetic wraps at 32 bits, in constants too. `0usize.wrapping_sub(1)` is
  `0xffff_ffff`. If the frontend folds constants in a `u64`, cut the result.
- A slice is two words, so it is as large as a `u64` and passes as well in one. The caller
  puts the words together for that, and the function takes them apart. State
  `[shape=u32x2]`, an aggregate layout fact of LowIR, on such a parameter, and each word
  passes on its own. A `u64` has no such shape.
- If you pass small aggregates between Rust functions in registers, "small" is also a
  number of words. A `String` has three, 12 bytes. In an `i128` it would cross each call
  through shifts of 128 bits, so pass it by address.
- The niche of `Option<&str>`, the discriminant of an `Option<usize>` and a vtable's
  entries have the size of a word.
- An `isize` offset may be negative. Extend it with its sign when an address
  needs 64 bits.
- `memcpy`, `memset` and `malloc` take a length of one word. WebAssembly checks the type
  of a function at the call, so a wrong one doesn't link or traps.
- `i64` and `f64` still have an alignment of 8, unlike on 32-bit x86.

[`words`](../../validation/suite/rust-wasi/tests/spec/words/main.rs),
[`aggregates`](../../validation/suite/rust-wasi/tests/spec/aggregates/main.rs) and
[`target`](../../validation/suite/rust-wasi/tests/spec/target/main.rs) print sizes, layouts
and results at the limits.

## Calls

`extern "C"` follows the
[basic C ABI](https://github.com/WebAssembly/tool-conventions/blob/main/BasicCABI.md):

- A record or union with one scalar in it, however nested, passes as that scalar. An array
  of one element counts as its element.
- Any other passes by address, and the caller owns the copy. An empty one is left out.
- A result follows the same rule. If it doesn't fit, the caller passes an address first,
  and the function returns nothing.
- An integer below 32 bits is an `i32` that the caller extends.
- An `i128` passes as two `i64`, and its result by address.
- The arguments of `...` are in memory at their own alignment, and the call passes the
  address. An `int` has 4 bytes there. In LowIR state each type with `argument_type`: a
  constant that an optimization puts in place of a variable would be an `i64`.

A call through a pointer traps unless the function has exactly the type of the
call. That also holds for two declarations of one function. On Linux many such mistakes stay
hidden. [`calls`](../../validation/suite/rust-wasi/tests/spec/calls/main.rs) has both directions
and calls the C library.

## The host

The host gives a module functions, each with the name of its module and its own:

```rust
#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    #[link_name = "random_get"]
    fn fill(buffer: *mut u8, length: usize) -> u16;
}
```

Two modules may use the same name, and the C library may define it too. So make the
symbol from both names, and state the import in LowIR:

```text
import @host_random_get "wasi_snapshot_preview1" "random_get"
```

[`imports`](../../validation/suite/rust-wasi/tests/spec/imports/main.rs) has all three.
A module that imports anything but the host's functions doesn't start.

The original `std` does the rest, once its `cfg`s choose the sources for WASI.
[`system`](../../validation/suite/rust-wasi/tests/spec/system/main.rs) reads and writes files in
the one folder that it may open. It also starts a thread, a process and a connection, which
all give an error of the kind `Unsupported`.

## One thread

No other thread can see the steps of an atomic operation, so load, add and store will
do. A `fetch_add` on an `AtomicU8` still wraps at 8 bits. A thread-local static is a
static. [`memory`](../../validation/suite/rust-wasi/tests/spec/memory/main.rs) has atomics, locks,
channels and thread-locals, and lets the memory grow.

## Panics

A panic calls the hook and then aborts: no destructor runs, and `catch_unwind` doesn't
return. Wasmtime exits with 134. You need no landing pads and no tables, and no second
set of libraries. [`panics`](../../validation/suite/rust-wasi/tests/spec/panics/main.rs)
prints what still happens.

## Vectors and memory

`core::arch::wasm32` is small. Most of its functions are portable `simd_*` operations, and
45 others call an LLVM intrinsic such as `llvm.wasm.swizzle`. If your LowIR has x86's
vector operations, they serve here, with a step more where the two differ:

| Intrinsic | Difference |
| --- | --- |
| `swizzle` | An index above 15 gives 0. `pshufb` looks at the top bit only. |
| `minimum`, `maximum` | A NaN wins, and -0 is less than 0. `minps` returns its second operand. |
| `q15mulr.sat.signed` | -1 times -1 is 32767. `pmulhrsw` wraps. |
| `alltrue`, `anytrue` | give an `i32`. Compare with zero first, then use `ptest`. |

A `relaxed` one may give any of a few results at the edges, so it needs no such step.
`memory.size` and `memory.grow` are the LowIR operations `memory_size` and `memory_grow`.
[`simd`](../../validation/suite/rust-wasi/tests/spec/simd/main.rs) has operands at the edges.
[C functions](../../validation/suite/rust-wasi/tests/spec/vector-calls/main.rs) that take
or return a vector, and their calls, need `simd128` in their own function.

`f32::floor`, `ceil`, `trunc` and `round_ties_even` are single instructions. Rust's `as`
and `i32.trunc_sat_f64_s` agree on every input. `i32.clz` and `i32.ctz` give 32 for a zero,
as `leading_zeros` and `trailing_zeros` do, so don't test for one.

## Linking

A module has one program's code, so there are no shared objects. Link the startup file
`crt1-command.o`, your objects and archives, and `libc.a` from the SDK. Leave out what
nothing refers to, but keep `#[used]` statics and exported functions.

A static in the section `.init_array` is not data here. The object lists the functions
that it names, and the linker calls them before `main`: those of `.init_array.101` before
those of `.init_array.200`, and those without a number last. There is no `.fini_array`.
[`startup`](../../validation/suite/rust-wasi/tests/spec/startup/main.rs) has a static with
one function, a table and a struct around a pointer.

`-C link-arg` and [`#[link(kind = "link-arg")]`](../../validation/suite/rust-wasi/tests/spec/link-arguments/attic.rs)
speak the words of LLVM's linker. An argument without a hyphen is an object or an archive to link
after the crates. Follow `-z stack-size=N` and `--export=NAME`, and refuse each word
that you don't know. The stack has 1 MiB by default, but a function can have
a larger frame: compile it, and let the test at its start find out whether there is room.
A build can bring its own startup file and C library: with `-C link-self-contained=no`
leave out yours.

A `cdylib` has no `main`. Link it with `crt1-reactor.o`. The host calls `_initialize` first and
then any `#[no_mangle]` function:

```sh
wasmtime run --invoke scaled counter.wasm 5 0.5
```

A `staticlib` is an archive for the SDK's Clang, whose program has the startup file. In
[`from-c`](../../validation/suite/rust-wasi/tests/spec/from-c/main.c) both sides print and one calls the other.
Leave out your own `libc.a`: the program is linked with the SDK's. The index of the archive is the same
as for ELF. Take the names from the objects' symbol tables, not from their exports.

A static with a `#[link_section]` is in memory as usual, and its initial bytes are also a part of
that [custom section](../../validation/suite/rust-wasi/tests/spec/custom-sections/main.rs) of the
module. Tools read those, as the ones that describe a component's interface do, so

- write the part even if nothing uses the static
- accept any name, not just one that an ELF section may have. It
  [can be empty](../../validation/suite/rust-wasi/tests/spec/custom-section-names/main.rs), but a
  linker needs `name`, `linking`, `reloc.*` and a few others for itself, so refuse these
- refuse a pointer in the value: a section can't have relocations
- treat `.init_array` as before, since its functions run before `main`

State the part in LowIR as a second global with `storage=metadata`.

## Without a system

The target `wasm32-unknown-unknown` has the same words, calls and panics, but no host that
it knows and no C library. Crates see `target_os="unknown"`, an empty `target_env` and no
`crt-static`:

```sh
rustgm --target wasm32-unknown-unknown --urustc-build-sysroot
rustgm --target wasm32-unknown-unknown --crate-type=cdylib shapes.rs
wasmtime run --invoke area shapes.wasm 2.5 3
```

- **Libraries.** The crate `dlmalloc` allocates. `compiler_builtins` with its feature `mem`
  defines `memcpy` and the like, and has the mathematical functions. Files, threads and
  sockets are `Unsupported`, and what a program prints is lost.
  [`system`](../../validation/suite/rust-wasi/tests/no-system/spec/system/main.rs) tries all of these. It imports `fd_write` itself
  to say what it finds.
- **Programs.** There is no startup file. The module exports `main`, which a host may call,
  and the `#[no_mangle]` functions of all crates. A program for WASI shows these functions
  too, and its entry `__main_void`.
- **Imports.** Two crates may declare the same function of the host. Write one import for
  an equal module, name and type: some tools replace each import once. A function that
  nothing defines is [an error](../../validation/suite/rust-wasi/tests/no-system/spec/refusals/main.rs), not an import from `env`.
- **Exports.** A host sees the address of a `#[no_mangle]` static as a constant global.
  Names by which crates call the allocator and the panic handler stay hidden.
- **Constructors.** No host knows that it has to call `_initialize`. So export a wrapper
  for each function. It calls the functions of `.init_array` and then the real one, at each
  call from outside and at none from inside. [`pair`](../../validation/suite/rust-wasi/tests/no-system/spec/pair/lib.rs) counts
  them. Leave the wrappers out if code or `--export` names `__wasm_call_ctors`: then
  somebody else calls it.
- **Vectors.** A host that lacks them refuses a module with a single one, and some do. Without
  `-C target-feature=+simd128`, use them only in functions that ask for them: vectorize no
  loop, and copy no 16 bytes at once.
- **Stack.** `wasm-bindgen` runs some functions of a module in an interpreter of its own, which
  knows constants, sums, loads, stores and calls, but no comparison and no `if`. So don't
  begin a function with a small frame by comparing the stack pointer. Load a word from the
  start of the frame and drop it: the stack begins at address 0, so without room the
  address wraps to one that no memory has, and the load
  [traps](../../validation/suite/rust-wasi/tests/no-system/spec/deep-stack/main.rs).
  Some versions of the interpreter store eight bytes but don't load them. So an unoptimized
  function must not read an `f64` or `u64` parameter back from its slot: use the
  [value it came as](../../validation/suite/rust-wasi/tests/no-system/spec/described/lib.rs).
- **Features.** The custom section `target_features` has the number of features and then
  each name, with a `+` in front, in order. `wasm-opt` and others read it. State the ones
  of the command line and those that the linked functions use. `-C strip=symbols` leaves the
  section out.

Many projects set arguments of LLVM's linker. These matter most:

| Argument | Effect |
| --- | --- |
| `--import-memory` | The memory is `env.memory`. It is exported only with `--export-memory`. |
| `--initial-memory=N`, `--max-memory=N` | Its size in bytes, a multiple of 65,536. Refuse one that is too small for the stack and the data. |
| `--export-table`, `--growable-table` | The host sees the table as `__indirect_function_table`, and may add to it. |
| `--allow-undefined` | A function that nothing defines is an import from `env`. |
| `--export=__heap_base` | A constant global with the first address after the data |
| `-s` | The same as `-C strip=symbols` |

Your own memory starts with zeros, so a static that is zero needs no bytes in the module. An
imported one may have been used before. Then clear these statics in a start function. In
[`given-memory`](../../validation/suite/rust-wasi/tests/no-system/spec/given-memory/main.rs) another module lends a full one.

## Required implementation

- **Option.** `--target wasm32-wasip1` and `--target wasm32-unknown-unknown`, with `--print cfg`
  and `--print target-features` for both.
- **Libraries.** `--urustc-build-sysroot` makes them, for `panic=abort` only.
- **Crate types.** Leave out a `dylib` or a macro crate with rustc's warning. Refuse one that
  has no other type.
- **Assembly.** `asm!` needs the feature `asm_experimental_arch` (E0658). An empty
  template, which `black_box` has, needs to work in `core`.
- **Refusals.** [`refusals`](../../validation/suite/rust-wasi/tests/spec/refusals/main.rs)
  has one `cfg` for each mistake.
- **Cargo.** `cargo run`, `test` and `build` with `--target wasm32-wasip1` compile build
  scripts and macros for the host.

## Grading

Run `make validation FEATURES=rust-wasi`, or one program:

```sh
make -C validation/suite/rust-wasi test CASE=tests/hosted-calls.json
```

The runner looks for `wasmtime`. You can name another host as for Cargo:

```sh
export CARGO_TARGET_WASM32_WASIP1_RUNNER="wasmtime run --dir=."
```

It checks that

- the ten programs of this lesson print what those of the pinned rustc print, with and
  without optimization
- the module has the custom sections that a program's manifest lists
- a library for one target is refused for the other
- a C program that the SDK's Clang compiles can use a static library
- a program links with the startup file and the C library that the command line names
- the [workspace](../../validation/suite/rust-wasi/tests/workspace/) with a build script and a
  macro runs and passes its tests under Cargo, and the host calls the functions of its module
  [`counter`](../../validation/suite/rust-wasi/tests/workspace/counter/src/lib.rs)
- the programs over `std` of all earlier lessons do in a module what they do on x86-64
- modules [without a system](../../validation/suite/rust-wasi/tests/no-system/) do what rustc's do, and have the same
  imports, exports and features. Two modules work together, C uses a static library, and
  Cargo builds a [workspace](../../validation/suite/rust-wasi/tests/no-system/workspace/)

[`suite.json`](../../validation/suite/rust-wasi/tests/suite.json) lists the 179 programs that
are left out: 115 use x86's own instructions, 38 unwind a panic, and the others need
threads, 64-bit words, `cfg(unix)`, ELF or functions that the C library lacks. Three programs print sizes and have their own output.

## Milestones

1. An empty `main` in a crate with `#![no_std]`, then `target`.
2. `words` and `aggregates`. Then build `core`, `alloc` and `std` in this order.
3. `calls`, `imports` and `system`.
4. `memory`, `panics` and `refusals`.
5. The programs of the earlier lessons.
6. `simd`, and the workspace.
7. The modules without a system.

When a program traps, `wasmtime` prints the functions that were running. If an earlier
lesson's program differs, compile it with `--emit=llvm-ir` for both targets and look for
the first `i64` that should be a word.
