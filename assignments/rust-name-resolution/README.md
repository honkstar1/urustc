# Modules and names

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-name-resolution/tests/) · [272 cases](../../validation/suite/rust-name-resolution/tests/manifest.json)

Use the [rust-items-and-patterns crate parser](../rust-items-and-patterns/README.md) to load modules and resolve names.
The fixed profile is Rust 1.101.0, edition 2024, on Linux x86-64. Later
assignments expand macros, check types, and lower executable code.

## Command-line interface

```text
rustgm --emit-names [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
```

Use rust-tokens's input and output options and rust-token-trees's `--cfg` options. When reading
standard input, use a virtual root source in the current directory for module
lookup.

## Required implementation

Load configured modules, intern semantic names, collect declarations and resolve
lexical references. A relative primitive-headed path first uses an actual module
member when one exists. When ordinary module lookup is missing, use the canonical
primitive and retain the remaining associated-member obligation. Nominal/alias
shadows, imports, explicitly qualified modules, privacy and ambiguity keep their
own lookup rules. Keep the rust-tokens–rust-items-and-patterns inspection modes. Use a source-provider
interface to pass loaded files from the driver to the resolver. Keep
filesystem and environment access in the driver.

Names use Unicode 17 NFC, remove raw-identifier prefixes and distinguish type,
value, macro, lifetime and label namespaces. Interned names occupy a shared byte
arena with dense IDs. Preserve physical spelling in immutable source images.
Borrowed literal payloads become checked source ranges; decoded payloads share
one pool per file. Loading another source must not invalidate existing facts.

Modules support inline bodies, `name.rs`, `name/mod.rs`, explicit `#[path]`,
configured path attributes and nested directory ownership. Diagnose conflicting
candidate files, missing files and circular inclusion. External modules in
blocks and non-ASCII filesystem module names require explicit paths. An explicit
file path acts like a `mod.rs` directory owner for child lookup. Parse each
canonical source path once, but give each inclusion its own module/scope identity.
The provider supplies both a canonical cache identity and the requested path.
Child directories follow the requested path, including aliases and symlinks;
canonicalization must not relocate them to a physical target directory.
Disabled declarations must never request files or resolve their contents.
Two declarations [may name one file](../../validation/suite/rust-name-resolution/tests/spec/hosted-module-files/main.rs).
Their types, implementations and statics are separate, so a later phase that
keys facts by source position must also tell the inclusions apart. A file whose
own `#![cfg]` fails removes its declaration, and the name is free for another.

A path can start with [`self::super`](../../validation/suite/rust-name-resolution/tests/spec/self-aliases/parents.rs).
Start in the current module and go up one level for each leading `super`.
Apply the same rule to named imports, globs and expressions. Reject a
path that [climbs above the crate root](../../validation/suite/rust-name-resolution/tests/spec/self-aliases/above.rs).
An import may end in `super` if it [gives the module a name](../../validation/suite/rust-name-resolution/tests/spec/hosted-relative-super-alias/main.rs),
as `use super::super as top;` does. Reject it [without one](../../validation/suite/rust-name-resolution/tests/spec/hosted-relative-super-unnamed-reject/main.rs).

Collect forward-visible items before resolving bodies. Keep primitive-type
fallback, block items, generics, parameter/local shadowing, closure capture,
item capture barriers, lifetime binders, labels and their scope boundaries
explicit. Initializers and let-else bodies precede new local bindings; condition
bindings are visible in the consequent, not its else branch or following code.
Guard-chain bindings are visible to subsequent operands and the arm body;
their initializers see earlier bindings, and neither later arms nor code after
the match can see them. Guard bindings can shadow the arm's pattern bindings.
Or-patterns must agree on binding names/modes. Constants and constructors in
patterns are references rather than invented local variables.

A free `const _` retains a distinct declaration, item key and initializer scope,
but contributes no binding named `_`. Repeated module/block declarations and
macro-generated copies remain separate items. Associated constants require a
name. The ordinary type and constant-evaluation phases still check every
retained initializer, including within unused functions. Public visibility does
not give an unnamed constant an export name; its semantic lint is
`unused_visibilities`.

In a [foreign declaration](../../validation/suite/rust-name-resolution/tests/spec/names/parameter-names/foreign.rs)
or a trait method with no body, separate parameters may use the same
name. Resolve each declared type. A function or closure with a body
still needs distinct bindings throughout its parameter list.

An opaque external type contributes an ordinary type-namespace declaration,
with its actual extern-block owner, visibility and source identity. Reexports
retain that identity; duplicates and private uses follow the ordinary rules.
The name kind is `foreign-type`, distinct from aliases and aggregates. Names
supply no value size, alignment or empty field list. rust-ffi/rust-library-bindings own the semantic
and language-binding consumers.

Associated functions, constants and type aliases require qualified paths; they
do not shadow bare lexical items of the same name. Ordinary items nested inside
a method still introduce lexical bindings in that body. Method-call syntax is
type-directed and belongs to the later method-selection contract.

For a bare generic argument, prefer an available type name; if no type exists,
resolve a single-segment const parameter or named constant in the value namespace.
An explicit const block resolves its contents as expressions, so `{N}` selects
the value even when a type also has that name. Checking whether the selected
argument has the declaration's required kind belongs to rust-generics.

Resolve nested use trees, aliases, underscore imports, self imports, globs,
reexports and import cycles. Direct/explicit bindings take precedence over globs;
different glob targets are ambiguous on use. Repeated paths to the same target
retain one definition identity. An import path that starts with a crate's name
[means the crate while globs are pending](../../validation/suite/rust-name-resolution/tests/spec/hosted-crate-before-globs/main.rs).
If a glob then brings another item of that name, the import
[is ambiguous](../../validation/suite/rust-name-resolution/tests/spec/hosted-crate-or-glob-reject/main.rs). So is one whose
first name [a glob and the prelude give to different items](../../validation/suite/rust-name-resolution/tests/spec/hosted-prelude-or-glob-reject/main.rs).

Where the globs of a library disagree about a public name, the library publishes
the definition of the first one. A crate that [uses the name](../../validation/suite/rust-name-resolution/tests/spec/hosted-names-ambiguous-abroad/main.rs),
directly, through an import or through a glob, takes that definition, with the lint
`ambiguous_glob_imports`, denied by default at the levels of the crate. An
identifier pattern never means such a name: it is a new binding. An item of the
crate itself hides the name, as it hides any from a glob.

What a library takes with a [glob for itself](../../validation/suite/rust-name-resolution/tests/spec/hosted-names-from-a-private-glob/main.rs)
is private. If a client names it, say so; the name is not unknown.

Imports follow namespace and privacy rules,
retaining each available namespace at its own effective visibility. A public
type re-export keeps an available restricted constructor or same-named function
at that narrower visibility; a public value can likewise retain a restricted
type. At least one available namespace must permit the requested import
visibility, and ordinary uses still enforce each name's privacy. Imports
preserve restrictions, including ancestor-restricted visibility and
tuple-constructor field visibility.
Direct trait members inherit the trait's visibility; items nested inside a
default method retain their own visibility. Anonymous imports retain their final
resolved type target and import identity without creating a binding named `_`.
An explicit import cannot widen its target's visibility.
[`self` and `super`](../../validation/suite/rust-name-resolution/tests/spec/hosted-keyword-reexports/main.rs)
stand for a module with the visibility of its `mod` item: `pub use super as
parent;` is an error in a module of a private one. The crate's root is public.
A dependency worklist
must wake affected paths and propagate changed glob bindings; do not rescan the
whole crate. Provisional ambiguity is not a final error while a stronger import
is still resolving. Replaced targets must update downstream aliases and globs.

Use the pinned Reference's [names](../../validation/suite/rust-course/reference/src/names.md),
[name resolution](../../validation/suite/rust-course/reference/src/names/name-resolution.md),
[modules](../../validation/suite/rust-course/reference/src/items/modules.md),
[use declarations](../../validation/suite/rust-course/reference/src/items/use-declarations.md), and
[visibility](../../validation/suite/rust-course/reference/src/visibility-and-privacy.md) chapters.

## Typed interface and exact text view

Keep source files and module instances distinct. Return typed scopes,
definitions, namespace bindings, imports, resolved references, and pending
expansion tasks. Each reference retains the definition visible at its source
position even if a later declaration shadows the name. Pass the typed records
directly to later phases.

IDs are decimal and zero-based. Source node IDs retain rust-items-and-patterns identities within a
file. File/module IDs follow configured source traversal; root module/scope are
0. Name IDs follow first interning. Parsing a loaded file interns its path,
lifetime and binding names in source order, including those in syntax that
configuration later disables; other names follow as resolution first needs them
(module loading, primitive names, declarations, then uses). Scope/definition IDs
follow deterministic creation order. Write the records in this format.

```text
name ID "NFC_NAME"
module ID name=NAME file=FILE scope=SCOPE parent=MODULE|root
scope ID module=MODULE barrier=BOOL parent=SCOPE|root
def ID NAMESPACE KIND name=NAME scope=SCOPE access=ACCESS [source=FILE:NODE] [members=SCOPE]
binding scope=SCOPE NAMESPACE name=NAME def=DEF ORIGIN ambiguous=BOOL access=ACCESS
ref FILE:NODE scope=SCOPE NAMESPACE TARGET
expansion FILE:NODE scope=SCOPE
eof files=COUNT modules=COUNT definitions=COUNT references=COUNT
```

Emit sections in that order. Bindings follow scope order, then first insertion
order; references follow semantic traversal. Name strings use Rust debug-string
escaping. Namespaces are `type`, `value`, `macro`, `lifetime`, `label`. Kinds are
`primitive`, `module`, `function`, `struct`, `constructor`, `enum`, `variant`,
`trait`, `builtin-trait`, `alias`, `const`, `static`, `generic`, `local`, `parameter`, `self-type`,
`macro`, `extern-crate`, `foreign-type`, `label`, `lifetime`. Access is `public` or `module:ID`.
Origins are `Direct`, `Import(ID)`, `Glob(ID)`; import IDs follow flattened use
leaf order. Targets are `def=ID`, `associated=ID`, `pending-expansion=SCOPE`.
Optional fields are omitted. Boolean spelling is `true`/`false`. End every line,
including the last, with LF. Hash iteration must not affect any output order.

Complete loading/resolution before writing any text. Errors return 1, empty
stdout, and `ERROR: file FILE: OFFSET: MESSAGE` on stderr; offsets are normalized
UTF-8 bytes. Exact required diagnostic bytes live in the fixture sidecars. An
import work budget of 1,000,000 plus 128 times the import count diagnoses excessive
retry work. Earlier parser budgets remain applicable. Long expression chains,
module traversal and arena destruction do not consume proportional call stacks.

## Later assignments

Macro captures remain opaque. Invocation owners become explicit expansion tasks;
missing ordinary references that depend on such a scope retain pending queries.
rust-macro-matching/rust-macro-expansion own matching, hygiene, macro scope, generated imports/items and completing
those queries. rust-name-resolution does not claim that an opaque invocation successfully expands.

Type-directed associated lookup retains its resolved base for later analysis.
Field/method selection, type inhabitation, callable validity, pattern usefulness
and borrow validity are later contracts. A variant can resolve in the type
namespace. rust-type-inference checks whether a type-namespace name denotes a usable type. Lifetimes `'static` and `'_` keep
their built-in meaning. Primitive scalar names are available. The supported
external metadata is deliberately small: `core`/`std` provide `ops::Drop`,
`marker::{Copy, Sized}` and `clone::Clone`. Trait modules are loaded on demand;
ordinary programs do not allocate this metadata. Their definition identities
survive aliases, reexports and globs. Prelude lookup respects `no_std` and
`no_implicit_prelude`, explicit external declarations and lexical shadowing.
An `r#` is not a part of a name: [`extern crate r#helper`](../../validation/suite/rust-name-resolution/tests/spec/hosted-raw-crate-names/main.rs)
finds the library `helper` and its `#[macro_use]` macros, and binds `helper`.
An `extern crate` item is private like any other, and it stands before the
crate's name in the extern prelude. Yet [a public import may widen it](../../validation/suite/rust-name-resolution/tests/spec/hosted-reexported-crate-declarations/main.rs):
that is the lint `pub_use_of_private_extern_crate`, denied by default, and the
import keeps its own visibility. `use NAME::{self as OTHER}` names the crate's
root instead, which is public.
The root can give another crate [the name `std` or `core`](../../validation/suite/rust-name-resolution/tests/spec/hosted-crates-named-core-and-std/main.rs).
Then `std::fmt` starts at that crate. The prelude, the library's own macros and
what `#[derive]` generates still have to find the real library.

Explicit crate-root `extern crate self as NAME` declarations make that actual
crate available through the extern prelude, including in nested modules and
macros. Inner declarations remain local; lexical shadowing, privacy and
`no_implicit_prelude` keep their ordinary effects. No library definitions are
synthesized for a self alias. User declarations with the same spelling remain distinct. These name facts
do not prove a bound or implement a trait; later semantic assignments own that
behavior. Other external paths still report unavailable metadata.

Iteration demand also loads canonical `Iterator`, `IntoIterator` and shared and
mutable slice/array iterator headers. Their names, scopes and definitions appear in
this view in deterministic creation order; loading these headers preserves
existing source reference identities. The name view does not prove iterator
applicability or execute a loop. rust-language-hooks owns those library contracts.

## Run the tests

Run the rust-name-resolution test target from the repository root.

```sh
make validation FEATURES=rust-name-resolution
```

[The test manifest](../../validation/suite/rust-name-resolution/tests/manifest.json) includes cases read from standard
input and cases run with a source file path. The latter can supply auxiliary
module files. To reproduce a module lookup failure, keep the fixture in its
directory and pass its path to `--emit-names`. Check that source files can be
reused through distinct module instances and that output is deterministic.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
