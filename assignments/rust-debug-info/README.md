# Debug information

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-debug-info/tests/) · [Cases](../../validation/suite/rust-debug-info/tests/outcomes.json)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

A debugger knows nothing about Rust. It reads tables in the program that say which
line an instruction belongs to, where a variable is and what its type looks
like. Write these tables, so that GDB shows a program of yours as it shows one of
rustc's.

This lesson extends [rust-cargo-builds](../rust-cargo-builds/README.md) and needs
Linux x86-64, GDB and `readelf`. No other lesson needs it, so you can do it later or
not at all.

## Try it

[`scopes.rs`](../../validation/suite/rust-debug-info/tests/programs/scopes.rs) has
three variables named `x`. Stop where the second one is hidden by the third:

```sh
cd validation/suite/rust-debug-info/tests/programs
rustgm --edition=2024 -g scopes.rs -o /tmp/scopes
gdb -batch -ex 'break scopes.rs:41' -ex run -ex 'info locals' -ex backtrace /tmp/scopes
```

GDB prints `x = "inner"` first, then the variables of the blocks around it. The
last line is `#0  scopes::main () at scopes.rs:41`.

The tables are DWARF. Version 4 is enough, and its
[standard](https://dwarfstd.org/dwarf4std.html) explains every name below. If you did
the [C++ course](https://github.com/urustc/urustc/blob/main/validation/suite/host-objects/README.md), your backend writes
lines, scopes and types already. What is new here is what the Rust frontend tells
it. `readelf --debug-dump=info` and `readelf --debug-dump=decodedline` show what you
wrote, and what rustc writes for the same program.

## Lines

Give each instruction the line and column of the expression that it computes. Some
have none of their own:

| Code | Place |
| --- | --- |
| The store of a `let` | The pattern or the initializer, not the whole statement |
| A method call in a chain | The method's name. In a chain over five lines each call has its line |
| `.await` | The keyword, also on a line of its own |
| The tests of a `match` | The `match`. The value of an arm is at the arm |
| Storing the parameters | The first line of the function, in the one that makes a future as well |
| What a block does at its end: drops and the return | The closing brace |
| Drops on the way out of a `return`, `break` or `?` | That expression |
| The code of a macro | See below |

Two flags of a line table's row matter to a debugger:

- **`is_stmt`.** A breakpoint at a line stops at the first row with this flag. If
  every row has it, a `println!` over several rows stops several times. In
  `let size = match ..` the value is stored after an arm has made it. Without
  the flag on that row, stepping goes from the arm to the next statement and
  not back to the `let`.
- **`prologue_end`.** A breakpoint at a function stops after its parameters have been
  stored. Set the flag on the first row of the body. GDB believes it while
  stepping only if the producer's name begins with `clang `, as rustc's does.

### Macros

Code from `macro_rules!` has two places: where the macro is written and where it
is called. rustc has this rule for the place that a debugger sees:

- The code of a macro of this crate is where the macro is written. That of any
  other macro, such as `println!`, is at the outermost call.
- `#[collapse_debuginfo(yes)]` on a macro moves its code to the call. `no` keeps it,
  and `external` is the rule above.
- `-C collapse-macro-debuginfo=no|external|yes` sets the rule for macros without the
  attribute.

What the caller passed in, such as `start` in `checked!(start, 50)`, keeps its own
place.

## Names

A function is named in two parts: the path of modules as nested
`DW_TAG_namespace` entries, and its own name below them. GDB joins them with `::`, and
`break scopes::sum` works.

- The own name of a generic function has its arguments: `largest<f32, 3>`.
- A method belongs to its type. Declare it inside the type's entry, and let the
  function's entry refer to that with `DW_AT_specification`. Then GDB shows
  the method after the type, as in `calls::Stack<u8>::push`.
- A function inside a function is in a namespace with the outer one's name.
- The program's `main` has the flag `DW_AT_main_subprogram`. Without it GDB's
  `start` stops in the C function `main`, and every stack ends with the library's
  functions that called yours.
- A closure is `{closure#0}` in the function around it, and an async body
  `{async_fn#0}` or `{async_block#0}`.

The tests accept every name for the method of a trait's `impl`. They want
the type and the method in it.

## Variables

A variable needs a name, a type, a place and a *scope*.

**Scope.** A `let` hides an earlier variable of the same name from the next
statement on. So each `let` begins a `DW_TAG_lexical_block` that lasts to the end of the
block. The arm of a `match` is a block as well, and its guard belongs to it.

**Place.** Without optimization each variable has a slot in the frame. Say where that is
with `DW_OP_fbreg`. Some have no slot, or not one of their own:

- A binding of a `match` may be a part of the value that was matched. Its
  place is an offset in that.
- A value without a size has no slot in many compilers. Give it a place all
  the same, or the debugger says that it was optimized out.
- What a closure captured is a field of the closure, which a parameter points to.
  Show it in the body by its own name, `count`. With `DW_OP_deref` and an
  offset, a place can lead through one pointer and another. If only a field was
  captured, as `pair.left`, call the variable `pair__left`.
- The variables of an async body live in the future if they are needed after an
  `await`. In the body they are reached as captures are.

A parameter needs its slot too, even if every read of it could use the register it came
in.

An optimizer moves values out of their slots. rustc writes lists of places for
such a variable, each for a range of instructions, and GDB finds it in a register.
You may leave the variable out instead. What you may not do is name a place that holds
another variable by now, as when two variables share a slot.

## Types

| Rust | DWARF |
| --- | --- |
| `u32`, `bool`, `f64`, `usize` | `DW_TAG_base_type` with the Rust name and an encoding |
| `char` | A base type with `DW_ATE_UTF` |
| A struct, a tuple, `&str`, a slice, a trait object | `DW_TAG_structure_type`. Tuples and tuple structs have fields `__0`, `__1`. A `&[T]` has `data_ptr` and `length` |
| `[T; N]` | `DW_TAG_array_type` |
| `&T`, `*const T`, `Box<T>` | `DW_TAG_pointer_type` with the Rust name |
| `fn(u8) -> u32` | A pointer to a `DW_TAG_subroutine_type`. The type of a function itself has its signature as the name |
| An enum without fields | `DW_TAG_enumeration_type` |
| Any other enum | A structure with a `DW_TAG_variant_part` |
| Type arguments | `DW_TAG_template_type_parameter` in a struct's entry |

A name has no crate or module in it. Those are namespaces, as with functions.

**Enums.** The variant part names its tag, a member with an offset and a type. Each
`DW_TAG_variant` has the value of the tag that selects it, `DW_AT_discr_value`. With a
niche the tag overlaps a field: in `Option<NonZeroU32>` it is the number itself, `None` has the
value 0, and `Some` has no value at all. That makes it the variant for the rest.

**Futures.** The type of an async body is an enum as well. Its tag is the field `__state`.
Its variants are `Unresumed`, `Returned` and one for each `await`: `Suspend0`,
`Suspend1` and so on. A suspended variant has the variables that are needed later, and
the future that it waits for as `__awaitee`. So a debugger can say where a future
that nobody polls has stopped.

**Types without a size.** A pointer to a `struct Tailed<T: ?Sized>` has a length or a vtable
when its last field needs one: `data_ptr` and `length` for `Tailed<[u16]>`, `pointer` and
`vtable` for `Tailed<dyn Debug>`. The struct's size is that of its other fields. The
slice at its end is an array whose `DW_TAG_subrange_type` has no `DW_AT_count`. The
printer for `Rc<str>` relies on that.

**Printers.** A `Vec` is a struct of structs. `rust-gdb` has Python code that prints it
as a list. It looks up the library's types and fields by their names, so it works if
yours are right. The section `.debug_gdb_scripts` tells GDB to load it.

Types contain each other. Write each one once, and refer to it by its offset. Make
an entry for a type only when a variable needs it, or the tables of a small program
describe the whole library.

## What may not change

The option is for debuggers alone. With `-C debuginfo=2`, `-C opt-level=3` must give the
same instructions and the same data as without it.

That is easy to get wrong. An optimization that merges two equal blocks has to
decide whose line the result has. Giving up because the lines differ changes the
program. Merge them, and take either. An optimization that asks "is this slot used?" must
not count a variable's entry as a use. The lessons on
[LowIR](https://github.com/urustc/urustc/blob/main/validation/suite/lowir-optimization/README.md) and
[machine code](https://github.com/urustc/urustc/blob/main/validation/suite/machine-optimization/README.md) check the same for
inputs of the backend (`make test-debuginfo`).

Without optimization there is a choice, and rustc chooses the debugger too: each
variable keeps its slot.

## Libraries

A generic function of a library is compiled by the crate that uses it. Its lines and
variables must come along in the metadata. So must the folder in which the library
was compiled, because its files are named relative to that.

- The unit has `DW_AT_comp_dir`, `DW_AT_name`, `DW_AT_producer` and
  `DW_AT_language` with the number of Rust, 0x1c.
- `--remap-path-prefix` changes the names of files and folders in the tables.
  `--remap-path-scope` says whether it does: `debuginfo`, `object` and `all`
  include them, and `macro` or `diagnostics` alone don't.
- If you do [incremental builds](../rust-incremental-builds/README.md), the lines of a
  generic body are now part of the library's interface.

`readelf` must read your libraries too. In an archive, a member with a long name has it in
a table of names, and the next member begins at an even offset.

## Required implementation

| Option | Meaning |
| --- | --- |
| `-C debuginfo=0`, `none`, or no option | No tables |
| `-C debuginfo=1`, `limited`, `line-tables-only`, `line-directives-only` | Functions and lines |
| `-C debuginfo=2`, `full`, `-g` | Also variables and types |
| `-C strip=debuginfo`, `-C strip=symbols` | The linked program has no tables |
| `-C collapse-macro-debuginfo` | See [Macros](#macros) |

The last `debuginfo` counts. Cargo passes it for a development build.

## Grading

Run `make validation FEATURES=rust-debug-info`, or one case:

```sh
make -C validation/suite/rust-debug-info test CASE=sessions/scopes
```

A [session](../../validation/suite/rust-debug-info/tests/outcomes.json) compiles a
program and runs it in GDB. GDB stops at lines with a mark such as `// [loop]`, and compares:

- the line, and the functions on the stack
- the *names and values* of all variables that the code at this place can name.
  Extra variables of the syntax, such as the iterator of a `for`, don't count
- the values and types of some expressions

All of them come from programs of the pinned rustc. `same-code` compares what is
loaded into memory with and without the option. `files` looks at the sections.

## Milestones

1. `files/asked-for`, `files/unit`, `files/entry` and `sessions/lines alone`: a unit, its functions and the line table.
2. `sessions/scopes`, `sessions/function entry` and `sessions/arms and returns`: slots, blocks and base types.
3. `sessions/numbers` and `sessions/records`, then `sessions/choices`.
4. `sessions/functions`, with namespaces and methods.
5. `sessions/closures`, `sessions/async bodies` and `sessions/a future and its state`.
6. `sessions/lines`, `sessions/macros at their calls` and `sessions/step into a function`.
7. `sessions/a library in another folder` and the two with renamed folders.
8. `same-code`. Then compile larger programs of your own at each level with and without
   the option, and compare them.

`llvm-dwarfdump --verify` finds entries that contradict each other, often before a debugger does.
