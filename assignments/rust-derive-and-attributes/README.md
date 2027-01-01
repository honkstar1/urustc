# Derive and attribute macros

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-derive-and-attributes/tests/) · [Host-tools contract](../../validation/suite/rust-derive-and-attributes/tests/suite.json)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

Extend the [rust-proc-macro-host host interface](../rust-proc-macro-host/README.md) to expand procedural
derives and attribute macros. Use ordinary typed expansion and name
resolution for their output.

Keep rust-proc-macro-host's abort profile when building the host and its dependencies,
including a dependency that invokes another macro. Check that the panic
strategy is part of the host's cache key before reusing a build in rust-panic-unwinding.

## Required implementation

Apply attribute macros in source order, replacing the attributed item
with the selected macro's output. Register permitted derive helper
attributes and append the items emitted by derives. Preserve nested
expansion order, source provenance, delimiter-none groups, and punctuation
jointness across host token conversions.

- **Order.** A macro may find what an earlier one left in a static, so the
  [order of expansion](../../validation/suite/rust-derive-and-attributes/tests/native/expansion-order.rs)
  is part of the language you implement. It is depth first: calls, attributes and
  derives expand in the order of the source, and what one leaves comes before
  what follows it. A derive's output expands before the next derive runs, and the
  macros inside the item after all of its derives. What names a macro that is not
  known yet waits. Once everything else has expanded, what waited is tried again,
  the last first. Only then does an import that a macro made give its names. If
  an argument of an eager builtin such as `concat!` has to wait, the whole call
  waits, and all its arguments expand again.
- **Attribute macros.** An attribute macro receives its arguments and the item
  with every other outer attribute still on it. Its output replaces the item
  in the same item list and expands next, so a later attribute reaches the
  output only if the macro returns it. Each entry is an outer attribute on an
  item: an inner attribute, a statement or an expression is an error.
  Check definition requirements on the items that survive replacement.
  For example, an attribute can consume an `extern` block containing
  `type Handle<T>;`. Reject that generic foreign type if the macro
  returns the block unchanged.
  A module with a file is [part of the input](../../validation/suite/rust-cargo-builds/tests/direct/module_input_user.rs)
  as `mod name;`. Read the file only if the output still declares the module.
  The grammar also has `unsafe mod`, which a macro may take. It is an error
  where it is still there after expansion.
- **Attributes of an invocation.** Those of `m!(..);` are read before it
  expands and then dropped. Reject [a value that is not a literal](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-invocation-values/main.rs)
  there, such as `#[doc = concat!("a", "b")]`, which expands on any other item.
- **Attribute values.** The value after `=` is an expression that must
  [expand to a literal](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-attribute-values/main.rs),
  whatever the attribute is and even if nothing reads it. A macro call there
  resolves in the scope of the item, and that of a module inside the module.
  `#![recursion_limit]` counts before any expansion, so it takes no call.
- **Owners.** For a rustc command line, every builtin attribute has a table
  of the [kinds of node it may stand on](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-attribute-owners/main.rs):
  a method and a closure count as functions, and so does the block that is a
  function's body. Elsewhere the attribute has no effect. Some are an error
  there (`#[inline]` on a struct), others `unused_attributes`, and
  `#[deprecated]` on an `impl` of a trait is `useless_deprecated`. Find the
  kind first, from the syntax and the block around it, then look it up. What a
  macro call in a block makes is a member of that block too. The lint has the
  level around the owner.
- **Diagnostic attributes.** `diagnostic::` is a tool with a few names. Any
  other name, or one whose feature the crate does not request, is a
  [warning wherever it stands](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-unknown-diagnostics/main.rs),
  `unknown_diagnostic_attributes`, and has no effect.
- **Arguments.** Each builtin attribute also has a fixed form, for example a word,
  one string or a list of known words. Check [the form](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-attribute-arguments/main.rs)
  wherever the attribute may stand, even if nothing uses it. Most mistakes are
  errors. A few are lints that are errors by default, so that `allow` accepts them:
  `ill_formed_attribute_input`, `invalid_macro_export_arguments` and
  `unknown_crate_types`. A second attribute of the same name is `unused_attributes`
  or an error, depending on the attribute, except where the two lists add up.
  The list of a builtin attribute stands [in parentheses](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-attribute-targets-and-forms/main.rs):
  `#[doc[hidden]]` is an error.
- **Parameters.** Those of a function pointer's type are [parameters like a
  function's](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-attribute-targets-and-forms/main.rs):
  `#[cfg]` can remove one, `#[allow]` may stand there and `#[inline]` may not.
  The `...` of a pointer or a declaration drops its attributes, except `cfg`,
  unread. A comment is an error there as on any parameter.
- **Names of lints.** A lint attribute may name [any lint of rustc](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-lint-names/main.rs),
  one that your compiler never reports too. `unknown_lints` warns about every other
  name, and `renamed_and_removed_lints` about a former one. Names count in order,
  so an `allow(unknown_lints)` helps those after it, in its own list too. The tool
  in front of `tool::lint` must be known. rustc reads lint attributes before
  it expands anything, so an unknown tool is an error even on an item that
  `#[cfg]` removes.
- **Test macros.** `#[bench]`, `#[test_case]` and `#[cfg_eval]` are attribute macros
  too, each behind a feature. Without `--test` the first two
  [remove their item](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-test-macros/main.rs)
  before anything in it is resolved, like `#[test]`. The last one configures its
  item, as a derive does, and changes nothing else.
- **Attributes of expressions.** A statement, a tail, an argument and an
  element of a list take attributes. Where the syntax needs the expression, as
  after `=` or an operator, the first attribute is an error without
  `stmt_expr_attributes`. What a macro returns follows its call's place. A
  tool's inner attribute (`#![rustfmt::skip]`) is unstable everywhere.
- **Registered tools.** A crate root can [register more tools](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-registered-tools/main.rs)
  (`register_tool`, unstable), for attributes, for lints or for both. One
  registered twice for the same use is `duplicate_tools`, denied by default, and
  `rustc` is reserved.
- **Documentation.** The options of `#[doc(..)]` are checked although only
  rustdoc reads them. An unknown one is `invalid_doc_attributes`; an alias
  that is empty or the item's own name, and `inline` beside `no_inline`, are
  errors. A comment on a statement, a match arm, a field of a pattern or a
  macro call documents nothing: `unused_doc_comments`. One on a parameter is an
  error.
- **Derives.** A procedural derive keeps its item and appends each member's
  output after it, in list order. The derive sees the item configured: a field
  or variant whose `cfg` fails is gone with its comma, and nested `cfg_attr`s
  are expanded. An attribute macro sees nested attributes as written.
  A macro crate keeps its statics for the whole compilation. You may run several
  derives at the same time only if none can find what another left behind, as
  [derives that count](../../validation/suite/rust-derive-and-attributes/tests/native/derives-in-turn.rs)
  do. The output must not depend on the number of threads.
  A deprecated item can have derives: `deprecated` is quiet
  [where a derive names it](../../validation/suite/rust-cargo-builds/tests/direct/deprecated_derive_user.rs).
  The span of the name decides. One that the derive made is the derive's, even if
  it is located at the input. A token taken over from the item is a use in the
  source.
- **Packed structs.** No reference to a field of one may exist, so
  [the derived `clone`](../../validation/suite/rust-derive-and-attributes/tests/spec/hosted-clones-of-packed/main.rs)
  copies each field out and clones the copy, and the parameters get a `Copy`
  bound. Derived comparisons, hashes and `Debug` do the same.
- An [extern crate marked with `#[macro_use]`](../../validation/suite/rust-derive-and-attributes/tests/expansion/macro-use.rs)
  makes procedural derives and attribute macros available in child
  modules. A list such as `#[macro_use(Describe)]` selects only the named
  entries. The derive still brings its helper attributes with it.
- **Helpers.** A derive's helper attributes are inert inside the item it
  derives from. On any other item, a helper name is an unresolved attribute.
  One [in front of its derive](../../validation/suite/rust-cargo-builds/tests/direct/early_helper_user.rs)
  is the lint `legacy_derive_helpers`, denied by default, which only the crate's
  levels decide, or those around the macro call that made the item. If an
  attribute macro in scope has the helper's name, that place is ambiguous.
  A derive entry used as an attribute is unresolved as well.
- **Generated modules.** A path in a module that a procedural derive generated
  may [name an item beside that module](../../validation/suite/rust-cargo-builds/tests/direct/derived_module_user.rs)
  as if it were imported, with the lint `proc_macro_derive_resolution_fallback`,
  denied by default. The module's own names come first and the preludes last.
  This holds for paths only, not for imports, patterns, the methods of traits
  or modules within the generated one, and for no other kind of macro. The lint
  has the levels of the generated syntax, not those of the item.
- **Re-exports.** A library may re-export a macro crate's entries, as serde
  re-exports serde_derive's `Serialize` and `Deserialize`. Its metadata names
  the host that serves each re-exported entry. A crate that depends on the
  library reaches the entry by path, import, renamed import or glob import,
  without naming the macro crate, and a derive brings its helpers with it.
- **Macro crates that use macros.** A macro crate may itself use macros
  through its libraries, as educe derives with enum-ordinalize's re-exported
  `Ordinalize`. Build those hosts first; they expand the macro crate's own
  graph session before its host is built.
- **Tokens.** An item's tokens keep their source locations. A fragment that
  `macro_rules!` substituted reaches the host as an invisible group.
  Punctuation keeps its spacing, and an expansion's own tokens come back
  exactly as it produced them.

Build the original `serde_derive` host crate and its locked dependencies
with your compiler, as [rust-proc-macro-host](../rust-proc-macro-host/README.md) builds macro hosts.
Compile a target application that uses its real `Serialize` and
`Deserialize` expansions. Use the host/target separation from
[rust-crate-builds](../rust-crate-builds/README.md) and the runtime environment from
[rust-std-bootstrap](../rust-std-bootstrap/README.md).

A course crate has no library `derive` expansion: its derive lists name only
`Copy`, `Clone`, `PartialEq` and `Eq`. A procedural derive therefore needs a
crate compiled over the std graph, where the original `derive` runs it. The
crate expansion view still shows a course crate's procedural output.

## Tool surface

Use the expansion inspection mode (`--emit-expanded-crate`) for token and item
replacement checks. Use the crate build and LowIR pipeline to build, link, and
run the complete application.

## Check your implementation

Exercise helper attribute lookup, order-sensitive replacements, nested
derives, joint punctuation, and groups without delimiters. Run native
serialization and deserialization round trips with the original macro
output and the selected Serde dependency graph.

## Grading

Run `make validation FEATURES=rust-derive-and-attributes`. The suite is
[outcomes.json](../../validation/suite/rust-derive-and-attributes/tests/outcomes.json), declared before any reference existed;
[tests/README.md](../../validation/suite/rust-derive-and-attributes/tests/README.md) describes its families. The pinned rustc's
results are recorded under `tests/oracles/`, with their hashes in
`tests/oracles.json`. The runner builds every host tool with your compiler.

- **Scripts:** the build scripts of proc-macro2, quote, serde_core and serde
  report the same status, directives and compiler probes as their rustc-built
  scripts.
- **Macros:** the `probe` and `herald` fixture crates and original
  serde_derive build into hosts. serde_derive's graph of syn, quote, proc-macro2 and unicode-ident is
  compiled by your compiler.
- **Expansions:** each success defines constants, read from the crate
  expansion view, that equal what the rustc-built program prints. Each failure
  exits 1 and names its cause.
- **Programs:** native programs print what the rustc-built programs print,
  including serde's round trips through real derived implementations and
  entries that a library re-exports. The Serde program also checks an
  internally tagged enum with `deny_unknown_fields`. Its empty record
  variant accepts an empty payload and rejects a field belonging to the
  other variant.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
