# Expansion and hygiene

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-macro-expansion/tests/) · [192 cases](../../validation/suite/rust-macro-expansion/tests/manifest.json)

Build on [rust-macro-matching](../rust-macro-matching/README.md) to expand macros throughout a crate and
resolve ordinary names after expansion. The profile is Rust 1.101.0, edition
2024, on Linux x86-64. rust-type-inference begins type inference. Later assignments cover
library hooks, procedural macros, older editions, and the remaining
attribute and lint behavior.

## Command-line interface

```text
rustgm --emit-expanded-crate [--cfg OPTION]... [--crate-name NAME] [--edition=2024] [-o OUTPUT] [SOURCE|-]
```

Use rust-tokens's input and output options and rust-token-trees's configuration options. Keep
the earlier inspection modes available.

## Required implementation

Expand configured crate syntax to a fixed point using a dependency worklist.
Generated definitions, imports, modules and invocations participate in the same
textual and path scopes as source-written syntax. Preserve mixed-site hygiene:
local variables and labels use definition contexts, captured syntax keeps its
context, ordinary item lookup follows call sites, and `$crate` has typed defining
crate identity. Honor macro exports, aliases, `macro_use`, local-inner rewriting,
shadowing and scope restoration. Diagnose unresolved calls, ambiguity, invalid
output syntax and recursion limits without repeatedly scanning the whole crate.

`#[macro_use(name)]` on an `extern crate` takes only the macros it names.
[Each name](../../validation/suite/rust-macro-expansion/tests/spec/hosted-macro-use-names/main.rs)
must be a macro at the root of that crate, exported or re-exported there. A
function, a macro without `#[macro_export]` and one in a module are errors, even
if nothing calls them. The macros are in scope in the whole crate, so such an
item has to stand [at the crate's root](../../validation/suite/rust-macro-expansion/tests/spec/hosted-macro-crates-at-the-root/main.rs).

The attributes of a crate or module are read [at the end](../../validation/suite/rust-macro-expansion/tests/spec/hosted-macros-after-module-attributes/main.rs)
of its items. A call in one, as in `#![doc = text!()]`, therefore finds the last
`macro_rules!` macro of that name inside, also one from an outer attribute of the
module. The lint `out_of_scope_macro_calls`, denied by default, reports it at the
levels of the crate or module, unless a `use` or `#[macro_export]` gives the same
macro by path. The attributes of any other item come before what it contains.

A glob import passes a macro on only to the modules that may see that import.
[Several globs](../../validation/suite/rust-macro-expansion/tests/spec/hosted-macro-through-globs/main.rs)
can lead to one module. A private import on one way neither gives the macro to
another module nor hides an open way to it. Globs can also form a cycle.

When one macro defines another, keep the context in which each
[captured identifier](../../validation/suite/rust-macro-expansion/tests/spec/hygiene/nested-captured.rs) entered the
outer invocation. A local introduced by the inner macro can have the
[same spelling](../../validation/suite/rust-macro-expansion/tests/spec/hygiene/nested-same-spelling.rs). Resolve each
use through its own expansion history. A local first declared after the
outer invocation cannot supply a missing binding.

A `macro` item is stricter than `macro_rules!`: an
[item that it writes](../../validation/suite/rust-macro-expansion/tests/spec/hosted-statics-of-opaque-macros/main.rs)
under a name of its own is visible only inside that expansion. Two uses in one block make
two statics. In return, [what its body names](../../validation/suite/rust-macro-expansion/tests/spec/hosted-private-names/main.rs)
is seen from the module that defines the macro. So a `pub macro` can read a private field and
use a path through a private module, wherever it is called. A name that the caller wrote is
seen from the caller's module.

A module can expose a local `macro_rules!` definition within the crate
using `pub(crate) use`. A private alias stays private. A public re-export
across the crate boundary requires `#[macro_export]`. A macro that
[another macro defines](../../validation/suite/rust-macro-expansion/tests/spec/hosted-exported-macros-of-macros/main.rs)
with `#[macro_export]` is found by its bare name, in textual scope, at the root or
through a glob import. `crate::made!()`, `$crate::made!()` and `use crate::made;` are
the lint `macro_expanded_macro_exports_accessed_by_absolute_paths`, denied by default
at the levels of the crate alone: such a path would need every expansion first. After
`pub use made as other;`, `crate::other!()` names the import and is fine. A captured `path`
can supply the [attribute name](../../validation/suite/rust-macro-expansion/tests/spec/expansion/forwarded-attribute-path.rs)
or the [macro path](../../validation/suite/rust-macro-expansion/tests/spec/resolution/crate-macro-paths.rs) of an
item or statement invocation.
For a [macro invoked through `self::super`](../../validation/suite/rust-macro-expansion/tests/spec/resolution/self-parents.rs),
start in the module selected by hygiene and climb one level per `super`
before resolving the macro name.

Remove a [disabled operand](../../validation/suite/rust-macro-expansion/tests/spec/hosted-configured-operands/main.rs) of a call, a tuple, an array or
a constructor before counting operands. `(#[cfg(no)] 1, 2,)` is still a tuple. After
the disabled statements in front of it are gone, the last block or `if` of a
macro's output gives the enclosing block its value.

A macro can generate an [attribute path](../../validation/suite/rust-macro-expansion/tests/spec/expansion/cfg-crate-root/nested.rs)
beginning with `$crate`. Preserve that token while checking the syntax
of a disabled `cfg_attr` branch. A trailing `::` still needs a segment.
At the start of a statement, a captured path can supply the constructor
of a [record or enum value](../../validation/suite/rust-macro-expansion/tests/spec/expansion/record-paths/). For
example, a generated function body can end in `$ctor { value: 42 }`.
A captured expression is complete even when it contains a path. A path
in an initializer, argument or match arm also ends the fragment there.
A path that includes trait arguments can supply a
[qualified call](../../validation/suite/rust-macro-expansion/tests/spec/expansion/trait-path-qualified.rs) such as
`<Source as $bound>::read(item, 42)` or a
[trait bound](../../validation/suite/rust-macro-expansion/tests/spec/expansion/trait-path-where.rs). Accept a
forwarded type in this position when it is a path. Reject a
[tuple](../../validation/suite/rust-macro-expansion/tests/spec/expansion/trait-path-tuple.rs) or an expression.

Use rust-macro-matching's typed captures and the ordinary parser for newly generated syntax.
Forwarded opaque fragments are installed from their typed facts. A capture can
begin at a forwarded fragment wherever Rust's grammar lets that fragment begin
it: an `item`, `stmt` or `vis` capture at any forwarded fragment, a `block` at
a forwarded block, statement, expression or literal. The fragment parser then
reads the forwarded fragment inside the capture, as a forwarded visibility
before `fn`, or fails without trying later rules. An `item` fragment is parsed
without an owner, so a function without a body and a `static`, `const` or
`type` without a value all match. The owner it lands in decides which kinds of
item it may be. After configuration, an item in a module, block or impl needs
its definition, an item in an `extern` block cannot have one, and a trait item
may omit it. A `path`
fragment, or a `ty` fragment that is a plain path, is a whole module-style path:
a use path (whose separator can only introduce a group or glob), a `pub(in ...)`
restriction or an item macro path. Such a path cannot carry generic arguments.

A rule can write attributes in front of an `item` fragment that has some of its
own, as in `#[repr(C)] $item`. The item then has
[one list of attributes](../../validation/suite/rust-macro-expansion/tests/spec/hosted-attributes-around-items/main.rs),
those of the rule first, as if one hand had written them all.

Settle nested statement expansions from the inside out. An
[empty final invocation](../../validation/suite/rust-macro-expansion/tests/spec/statement-forwarding/empty-output.rs)
contributes no tail. When the last remaining statement is an expression
without a semicolon, show it as the tail, including when it came through
a [forwarded statement](../../validation/suite/rust-macro-expansion/tests/spec/expansion/fragment-forwarded-starts.rs).
Keep the original invocation records for both expansions.

An `expr` fragment that holds a macro call is an expression wherever a rule puts
it in one. But in [`$action;`](../../validation/suite/rust-macro-expansion/tests/spec/hosted-statements-from-fragments/main.rs)
the call is the whole statement. Expand it like `add!(sum, 2);`, to as many
statements as its rule writes.
A pattern takes an `expr` fragment that is a literal or a negated one, and a
path as the bound of a range. If the fragment is
[a macro call](../../validation/suite/rust-macro-expansion/tests/spec/hosted-macro-calls-as-forwarded-patterns/main.rs),
expand it as an expression first and then ask this of its output.

Eager builtins wait for expanded argument facts; source includes cache parsed
fragments. Keep source provenance, expansion ancestry and syntax hygiene
distinct. Every library I/O or environment dependency is an explicit provider
input at the driver boundary.
See [Macros by example](../../validation/suite/rust-course/reference/src/macros-by-example.md) in the pinned Rust Reference.

Source diagnostic attribute values also use this worklist. rust-library-bindings owns their
source-provider authority and exact identity data; rust-editions owns complete attribute
form closure. Retain the original attribute and one demanded expression root,
including opaque forwarding. Resolve actual macro definitions and aliases in
the proper module scope. An external-module declaration keeps its source file
while lookup uses the child module. Do not treat arbitrary constant expressions
as literal metadata or enter ordinary body scopes for invalid values.

## Text view

The view begins with `expanded-crate 1` and writes the following records in order.

```text
macro ID name=NAME module=MODULE context=CONTEXT introduction=CONTEXT source=FILE:NODE|builtin rules=COUNT local-inner=BOOL
macro ID name=NAME module=MODULE context=CONTEXT introduction=CONTEXT source=builtin builtin=NAME
invocation ID context=CONTEXT parent=CONTEXT macro=ID source=FILE:NODE original=START:END generated=START:END rule=ID|builtin parser-calls=COUNT
file FILE
[include-template Expression|Statements|Items(Module), only for cached sources]
[rust-items-and-patterns configuration and syntax records]
origin START:END source=FILE:START:END context=CONTEXT|inherit
end-file FILE
[rust-name-resolution name-resolution records]
end-expanded-crate files COUNT modules COUNT macros COUNT invocations COUNT captures COUNT definitions COUNT references COUNT
```

The two macro forms distinguish declarative definitions from builtins. Macro and
invocation IDs follow creation/expansion order, which is depth first: what an
invocation leaves is expanded before what follows it in the source. An eager
builtin's arguments [come right after it](../../validation/suite/rust-macro-expansion/tests/spec/include/resources/lib.rs).
Context 0 denotes physical source;
context N identifies invocation N−1. Introduction/parent contexts record expansion
ancestry, while token origins retain syntax hygiene independently. Builtins have
no invented source definition node or matcher rule. `parser-calls` counts ordinary
fragment-parser callbacks from matching, the single argument-list parse for
an eager builtin, and a demanded uncached include-source parse. A forwarded opaque fragment does not need another callback.

Cfg name/value predicates consume captured string literal roots directly,
including literal-root expression and metadata forwarding. They do not promote
arbitrary opaque expressions. A macro can hand a captured value
[to another file](../../validation/suite/rust-macro-expansion/tests/spec/hosted-attribute-values-across-files/main.rs):
the position in its syntax counts in the text of the capture, not in that of
the attribute that is read. Demanded `target_has_atomic_load_store` uses retain
their actual `cfg_target_has_atomic` feature or macro-allowance authority even
when false. Earlier disabled owners and unselected nested `cfg_attr` attributes
retain the ordinary ordering rules.

Per-file syntax IDs index retained arenas. The rust-items-and-patterns `active` record identifies the
configured tree; inactive original nodes may remain as provenance. An
`include-template` unit retains unexpanded source facts for reuse and provenance.
It is not an additional module or executable body: semantic traversal starts
from module roots and reaches the installed copies. File counts include these
cached sources. Offsets use
the normalized, append-only spelling image, with origin records mapping generated
ranges to their parents. These images and records are diagnostic views, never
inputs reparsed by a later phase. Literal values are read directly from the
source unit's typed storage without cloning its syntax arena.

Name IDs use the rust-name-resolution spelling table, now including the early builtin prelude and
ordinary item declarations. Name definitions can additionally have kind
`builtin-macro`. Successful output contains fully resolved ordinary names and no
pending expansion references. Source failures emit no view bytes, exit 1 and
report `ERROR: file FILE: OFFSET: MESSAGE` on stderr. Error offsets refer to
normalized physical source, not the appended expansion image. When applicable,
subsequent lines report innermost-first expansion ancestry:

```text
  in macro NAME at file FILE: OFFSET; defined at file FILE: OFFSET
  in macro NAME at file FILE: OFFSET; builtin
```

A captured expression keeps its original physical error location. A failed
expansion can report its selected definition even before an invocation record
has been committed. Module parse errors retain their introducing expansion,
including when the invalid file has not yet entered the source registry. These
are RustGM diagnostic messages; rustc's wording and note layout are not an oracle
contract.

## Built-in macros

This assignment implements `cfg!`, `line!`, `column!`, `file!` and `module_path!`
using typed literals. `cfg!` takes one predicate and, like `#[cfg]`,
[a comma after it](../../validation/suite/rust-macro-expansion/tests/spec/hosted-predicates-with-a-comma/main.rs).
Location builtins accept no arguments. `file!` follows the
physical invocation cause and retains the requested source path, including
symlink aliases, leading `./` and `..`; redundant interior `.` components are
normalized. Stdin is named `<anon>`. `module_path!` uses the module receiving the
expansion, including modules generated around a captured invocation. Function
names do not become module-path components. A component that is a
[keyword](../../validation/suite/rust-macro-expansion/tests/spec/hosted-raw-module-paths/main.rs)
starts with `r#`.

`--crate-name NAME` supplies that path's first component. Otherwise the first
root `#![crate_name = "NAME"]` wins, then the input filename stem (with dashes
replaced by underscores), or `rust_out` for stdin. An explicit name must agree
with a root attribute. Empty names, characters other than letters/digits/`_`,
malformed duplicate attributes and `crate_name` inside `cfg_attr` are errors.
These identities do not require source reparsing or filesystem calls in the
compiler library.

`stringify!` consumes classified tokens without expanding its arguments. It walks
retained opaque fragments by identity and produces an owned string literal, with
no fragment-parser callback. Captured tokens occupy one shared arena; repeated
or forwarded substitutions do not duplicate that storage. Unicode identifier
spellings normalize to NFC. Source spacing, macro-template spacing, delimiter
edges and invisible fragment boundaries remain distinct. Direct documentation
comments retain their spelling; matching them as token trees can desugar them
into attributes before stringification.

The pinned stringification layout uses a 78-byte target width, with at least
60 bytes available after indentation, consistent brace edges and independently
wrapping contents. Long individual tokens may exceed that target. The iterative
walker diagnoses more than 1,000,000 token visits or 4,096 nested continuation
frames. Use the resulting string as the builtin's value. The typed input
remains the source of syntax and provenance.

`concat!` and `compile_error!` use eager argument expansion. The ordinary parser
reads the comma-separated argument list once. Nested invocations enter the same
resolution worklist; an explicit dependency count resumes the builtin after
those invocations finish. Delayed definitions and imports do not cause another
argument parse. Temporary argument nodes retain their source spans and typed
literal storage and are retired after the resulting value is installed.
For an eager builtin, `parser-calls=1` records that argument-list parse; the
first include in a grammar context adds one for parsing the included source.

`concat!` accepts strings, characters, booleans and numeric literals, including
unary-negative numeric literals. Integer spellings become decimal magnitudes;
float spellings keep their decoded decimal text without suffixes or underscores.
A trailing comma is allowed. Parenthesized literals, blocks, arbitrary constant
expressions, bytes, byte strings and C strings are rejected. `compile_error!`
requires one eagerly expanded string and diagnoses its contents. Both preserve
ordinary macro shadowing. `concat_bytes!` remains unstable in Rust 1.101.0 and is
outside this stable-language profile. Library-dependent builtin expansion is
owned by the later language/library hooks rather than fabricated external names.

An `include!` in expression or statement position stands for
[one expression](../../validation/suite/rust-macro-expansion/tests/spec/hosted-include-one-expression/main.rs).
More tokens in the file are the lint `incomplete_include`, denied by default, at
the levels of the place that includes it. Where it is allowed, ignore them, but
they must still be tokens with matched delimiters.

A `mod name;` in an included file looks for its file from the directory of that
file, with or without `#[path]`. The same holds if a
[macro called there](../../validation/suite/rust-macro-expansion/tests/spec/hosted-modules-of-included-macros/main.rs)
makes the declaration: what counts is the file of the outermost call, not that of
the macro's definition.

`env!`, `include_str!` and `include_bytes!` also expand their arguments eagerly.
`env!` requires a string name and optionally a string diagnostic for an absent
variable. Missing values and non-Unicode values fail; the custom diagnostic
applies only to absence. Each lookup is an explicit source-provider request,
cached for that compilation. The library has no ambient process environment.

Resource includes require one string path. Relative paths use the requested
source filename at the invocation's physical expansion cause, including aliases;
a relative path from anonymous stdin is rejected. Absolute paths are allowed.
Repeated normalized requested paths share a provider read. `include_str!`
requires UTF-8 and preserves all original content, including BOM, CRLF and bare
CR. `include_bytes!` accepts arbitrary bytes and produces a typed byte string.
These resources are not parsed as Rust and do not create source syntax units.
Disabled code and discarded macro input request no resources. Drivers implement
raw-byte reads separately from normalized Rust source reads.

`include!` eagerly obtains one string path, then parses the included source with
ordinary source normalization and a bounded cursor. It supplies module items or
one expression; statement-position includes still require one expression. Type,
pattern, trait/impl/foreign-item positions and inner file attributes are rejected.
An item include strips a shebang. An expression include keeps it. Reject
trailing tokens after an included expression.

Canonical file identity plus grammar context keys the syntax cache. Requested
aliases retain their own observable paths while reusing parsed facts. Repeated
insertions copy typed arenas and decoded literals directly into the receiving
unit, then expand independently in each caller's scope. Included syntax is
unhygienic and retains physical file/line origins. Modules declared inside it
start beside the included file; directory ownership is restored after that
subtree. Recursive includes use the same bounded expansion worklist. Inactive
includes perform no reads. Source reads remain injected provider operations.

`option_env!`, formatting/assertion facilities and other expansions that need
library identities belong to rust-language-hooks's language/library hooks. rust-macro-expansion does not invent
external core/std definitions to make those calls resolve.

## Run the tests

Run the rust-macro-expansion test target from the repository root.

```sh
make validation FEATURES=rust-macro-expansion
```

The [cfg fixture](../../validation/suite/rust-macro-expansion/tests/spec/builtins/cfg.rs) and its
[expected output](../../validation/suite/rust-macro-expansion/tests/spec/builtins/cfg.rs.ref) show one complete
expanded-crate record. The full [manifest](../../validation/suite/rust-macro-expansion/tests/manifest.json) also covers
hygiene, generated items, expansion diagnostics, and source includes.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
