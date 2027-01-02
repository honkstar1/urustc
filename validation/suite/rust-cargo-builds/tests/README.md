# PA45 tests

Run `make -C pa45 test` from the repository root. The Makefile builds your
compiler and passes its path to `scripts/grade_cargo.py`. The grader
prepares a sysroot under `obj/pa45/toolchain`. To use an existing compiler,
pass `RUSTGM_TEST_APP=/absolute/path/to/rustgm`. To run part of the suite,
pass `PA45_ARGS='--family workspaces'` or `PA45_ARGS='--case NAME'`.

`outcomes.json` declares every case and its expected outcome before any
oracle exists. For each case, the grader works in this order:

1. The pinned rustc 1.101.0 and its Cargo run the case first. Their results
   are the oracle.
2. The oracle must match the declaration. A mismatch is a grading error, not
   something to bless.
3. Your compiler runs the same case in a fresh folder, and the grader
   compares the two.

The pinned toolchain's results are saved under `obj/oracle-cache/pa45`. Each
result's key hashes the pinned tools, the grader and the case's inputs, so
the pinned toolchain runs again only after one of those changes. Pass
`PA45_ARGS=--fresh-oracle` to rerun it anyway.

Results go to `obj/tests/pa45/<time>/results.json`, one row per case. A
failing case keeps its folders for diagnosis.

## Families

- `options/` (**options**): one rustc command line per case. Each case
  compares:
  - the exit status
  - for queries such as `-vV`, `--print cfg` and `--print file-names`, the
    standard output. Each sysroot is written as `SYSROOT`, and rustc's
    `LLVM version` line is left out.
  - for builds, the names of the files left behind, covering `--emit`
    naming, `-o`, `--out-dir`, `-C extra-filename`, `@file` and
    build-script probes on standard input

  A case with a `difference` is an option the census below classes as later,
  stage B or rejected: rustc accepts it, and your compiler must fail with
  status 1 and an error that names the option.
- `direct/` (**direct**): command lines a person types, covering:
  - `rustgm main.rs`, `-o` and `--out-dir`
  - a library used through repeated identical `--extern` arguments
    (`extern-library`) and a conflicting pair of providers under the
    same alias (`extern-conflict`)
  - `extern-crate-searched`: a [program](direct/searched/main.rs) whose crates
    only its `extern crate` items name, one of them written by a macro. They are
    in a folder of `-L`. With `-L dependency=` neither these items nor an
    `--extern` without a path find them (`*-dependency-folder`)
  - `macro-item-lints` denies `unreachable_pub` in a [program](direct/macro_items_user.rs)
    whose [procedural macros](direct/macro_items.rs) write a `pub` item and the
    braces of another. In the diagnostic case `macro-item-lints-own` the
    program writes the item itself. It also denies `unsafe_op_in_unsafe_fn`:
    a macro's call `Part::first()` has only its first name from the program,
    and in `macro-item-lints-own-call` the whole call is the program's. Of
    braces that a macro gives the place of a function's body,
    `unused_braces` reports those on one line, as in `macro-item-lints-one-line`.
  - `macro-module-input` gives [attribute macros](direct/module_input.rs)
    [items with module files](direct/module_input_user.rs) in them, and an
    `unsafe mod` that the macro replaces. Only the compiled source may not
    declare one.
  - `compiled-std` uses a sysroot with installed artifacts and no library
    sources. Build ordinary programs with both panic strategies and run a
    test harness over the original `test` crate.
  - `compiled-local-symbols` builds [one library](direct/compiled/twin.rs)
    twice with distinct `-Cmetadata` values. Delete the source and link
    [both versions](direct/compiled/use_twin.rs) under different aliases.
    Each copy of the private helper must read its own byte string. The
    explicit export that resembles a generated name must return `!`.
  - `compiled-clashing-symbols` links a [library](direct/compiled/clashing.rs)
    and a [client](direct/compiled/use_clashing.rs) that give the same C symbols
    other signatures. The library's `#[inline]` functions are compiled into the
    client, beside its own definitions.
  - `compiled-inline-reader` removes the [library source](direct/compiled/reader.rs)
    before optimizing the [client](direct/compiled/use_reader.rs).
    The program must link without a definition of `optional_input_byte`
    because every call to `read` selects the slice. Direct calls, a
    library-supplied function pointer and a trait object must agree
    at each index. A [second client](direct/compiled/read_external.rs)
    supplies the missing symbol and takes the address of `read`. At
    levels 0 and 3 the pointer must return `!` from the external source
    and `a` from the slice. Direct calls also check the end of the slice.
    The library's `next_index` computes a constant in the client and
    wraps at runtime even when the client enables overflow checks.
  - `compiled-private-path` removes the [library source](direct/compiled/ledger.rs)
    and links [its client](direct/compiled/use_ledger.rs) without a
    definition of `optional_audit`. Only the private `settle` refers to it, on
    a path that its one caller never asks for.
  - `compiled-small-accessor` removes the [library source](direct/compiled/accessor.rs)
    and [re-export source](direct/compiled/reexport_accessor.rs) before
    optimizing [the client](direct/compiled/use_accessor.rs) at level 3.
    Compare direct calls to small accessors and derived `Clone` methods
    with function pointers in a constant and a static. The client must
    eliminate a call to `missing_entry` behind a small predicate with no
    inline hint and link without the unused foreign fallback. A
    [second client](direct/compiled/accessor_external.rs)
    defines the fallback and calls `Table::lookup` through a function
    pointer at levels 0 and 3. Check `read_first`, `record` and
    `record_choice` as well. The first two can use the provider's
    native entries even in an optimized build. In the first client the
    log must contain `[17, 17]`. The second must record `[10, 17, 99, 17]`.
    To check repeated work, inspect the first client's lowered functions
    before optimization. Check that the two unannotated wrappers are
    external calls and that the hinted choice is available to inline.
  - `compiled-generic-relays` compiles the [provider](direct/compiled/relays.rs)
    at levels zero and three, removes its source, then builds the
    [client](direct/compiled/use_relays.rs) twice at level zero. Both runs
    must preserve pointer identity and ownership, choose the second argument
    in `reversed`, and count three calls. In both `client0.ll` and
    `client3.ll`, inspect `selected` for a direct call to `element` and
    `through_boundary` for a call to `boundary`. The same checks apply
    when a client imports a library built before this optimization.
  - `compiled-boxed-receiver` removes the library source and instantiates
    a closure for two element types. It copies the payload through a
    temporary box, checks both returned pointers and observes one guard
    destructor per invocation.
  - `compiled-boxed-tree` drops a generic tree returned by a trait
    object. The client reads a counter from the library after filtering
    out one value and after mapping another. Each caption must be
    destroyed once.
  - `compiled-tokens` removes the parser library source, reads two
    borrowed tokens in a client and checks the exhausted stream.
  - `compiled-token-method` uses the same library without annotating the
    returned references. Select a method on the first token after reading
    the second.
  - `compiled-token-escape` rejects a client that tries to return
    a borrowed token for the static lifetime.
  - `compiled-palette` borrows an array from an imported associated
    constant as the fallback for an optional slice.
  - `compiled-palette-cell` rejects a static borrow of an array of cells
    from the same library. The cells allow mutation through a shared borrow.
  - `compiled-sections` links a Rust library after removing its source.
    One function returns the value the client checks. Another calls
    an undefined foreign function. Discard the unused function and its
    reference, even with optimization disabled.
  - `compiled-diamond` removes each library source after compiling it.
    Two libraries use the same generic instance. Their client calls a
    different instance through a re-export and runs as a program and a test.
  - `compiled-archive-mismatch` replaces the provider archive after its
    dependent used the original metadata. The native link must reject the
    mismatched builds. `compiled-stale-dependent` replaces **both** the
    metadata and the archive with a new build. They match each other,
    but the caller still requires the previous build.
  - `compiled-allocators` imports a library that selects the global
    allocator. Reject a second selection in the consumer. The diamond
    uses a single selection shared by both branches.
  - `compiled-hidden-wrapper` calls a generic method after the provider's
    source is removed. `compiled-conventions` checks distinct calling
    conventions through metadata and rejects a mismatched pointer.
    `compiled-const-limit` checks short and permitted evaluations.
    `diagnostic-const-limit` checks the denied evaluation and its location.
  - `compiled-visibility` removes a metadata-only provider. A public generic
    function remains callable and a direct call to its private helper fails.
  - `extern-dylib-and-rlib`: a program with both files of a crate, as Cargo
    names them, has the `rlib` in it
  - a `cdylib` and `rlib` built together, with one client using the shared
    library's C functions and static and another using its Rust API
  - `object-*`: `--emit=obj` for a [C program](direct/object/scale.c) that is
    linked with the [crate's object](direct/object/scale.rs) alone, and beside a
    program. `print-link-args` and `save-temps` tell and keep what a build
    otherwise hides
  - `staticlib-*`: a [C program](direct/staticlib/shelf.c) is linked with a
    static library, with the arguments that `--print=native-static-libs`
    names. One of them no longer has the Rust sources. The same
    program is linked with the `cdylib` of the same compilation. One library
    has no `std`. One has a C library in it, and leaves
    another to the program. One [names a C library again](direct/staticlib/again.rs)
    after another that calls it. One is made again with `-C incremental` after a
    dependency changed
  - `static-libc`: a [program](direct/static_libc.rs) with the C library in it, by
    `-C target-feature=+crt-static`, unwinds and has threads
  - `link-*`: an object that [only registers itself](direct/staticlib/enrol.c)
    counts how much of an archive the program has under each modifier of
    `#[link]` and `-l`, and `-l` gives a library another name
  - `link-carried*`: a [crate](direct/staticlib/carried.rs) has two C libraries
    in its `rlib`, one of them whole. Their files are gone when programs and
    libraries for C are linked with it. A build script's `-l` does the same,
    and `-C incremental` notices a new version of the C library.
    `link-left-out` still needs the file of a library with `-bundle`
  - `cdylib-shows-its-parts`: a C program calls functions of a dependency
    and of a C library through a shared library
  - `cdylib-shares-statics`: a [C program](direct/staticlib/panel.c) changes the
    statics of a [crate](direct/staticlib/meter.rs) in a shared library. Without
    position-independent code it has copies of them, which the library must use
  - `-C overflow-checks`, `-C panic` and `-C debug-assertions`
  - `@file`
  - `--test`: a harness with top-level and nested tests, `#[ignore]`,
    `#[should_panic]` and tests returning `Result`, run with libtest's
    options (`--test-threads`, filters, `--ignored`, `--include-ignored
    --exact`, `--skip`, `--nocapture`, `--list` and the JSON list)
  - `--test` on [empty input](direct/empty_harness.rs), a
    [crate doc comment](direct/documented_harness.rs), and a
    [configured-out item](direct/disabled_harness.rs) or
    [crate](direct/configured_out_harness.rs). Each harness
    reports zero tests and accepts `--list`.
  - `--test` over tests that [repeat an attribute](direct/repeated_harness.rs)
  - `--test` over tests whose [names are keywords](direct/raw_names_harness.rs)
  - `--test` over a [large set of tests](direct/many_tests_harness.rs)
  - `--test` over a crate that calls a library through `--extern`, where
    `#[should_panic]` and `catch_unwind` expect the library's overflow check
    to unwind

  The grader compares each step's status, the files left and each program's
  exit status and output with the rustc-built program's. The rustc-built
  harness must also report the test counts the case declares.

  Program output is compared without thread ids, without test timings
  (`finished in T`) and without the `RUST_BACKTRACE` note. A panicking
  program built by RustGM omits that note, and `RUST_BACKTRACE=1` prints no
  backtrace, because the hosted std is built without std's `backtrace`
  feature. This is a documented difference.
- `diagnostics/` (**diagnostics**): a failing compile in the `human`,
  `short` or `json` format. The wording is yours. The checks are:
  - The output follows rustc's form:
    - human: `error[CODE]: message`, then ` --> file:line:column`
    - short: `file:line:column: error[CODE]: message`
    - JSON: one message object per line, with rustc's keys and spans
  - The primary span names the same file as rustc's. Human cases with
    `position` also compare the line and column. The [expansion cases](diagnostics/expansion/first.rs)
    remove the provider source before invoking imported macros and check
    missing format operands in plain, escaped and raw strings. They also
    locate bad counts, format traits, unmatched braces and unused values.
    [The long evaluation](direct/compiled/long_eval.rs) checks the loop's
    position even though the array length supplies the lint level.
  - Any error code you give equals rustc's.
  - The output ends with rustc's `aborting due to` summary.

  The cases include:
  - E0554 under the stable channel
  - an error in a module file
  - standard input
  - an error inside a macro expansion
  - a lint capped to a warning
  - a constant that panics while a program is only checked
  - an option that nothing declares, at the lint level
    [around its attribute](diagnostics/options_around/main.rs)
  - names of lints and tools that do not exist, in
    [an attribute](diagnostics/lint_names.rs) and in [options](diagnostics/lint_options.rs)
- `workspaces/` (**workspaces**): each case runs
  `cargo build --offline --locked --message-format=json` (or `check`) with
  `RUSTC` set to each compiler, a private `CARGO_HOME` and target folder.
  The two builds must produce the same compiled units, and every program
  must give the same exit status and output.
  - `library`: two crates, a renamed dependency, features and
    `include_str!`.
  - `five`: a build script that writes code to `OUT_DIR` and sets
    `rustc-cfg` and `rustc-env`, a local crate named `hashbrown`, and a
    derive macro.
  - `archive`: one crate is a `staticlib` and a `cdylib` at once. Its
    dependency changes, and both are made again.
  - `native` compiles two C functions into separate sections of one
    archive member. The runner calls `shim_triple`. Linking succeeds
    only if the linker discards the unused function and its reference
    to an undefined helper.
  - `mixed`: a crate-root invocation of `macro_rules!` generates the
    [derive entry](workspaces/mixed/derive_macros/src/lib.rs). A library
    re-exports it beside its trait under one name. Another package's
    library and program share a crate name. The grader passes an installed
    sysroot with neither library sources nor the procedural-macro server
    sources. Both invocations of the derive must report that debug
    assertions were on for the macro. The program reports that its own
    debug assertions were off.
  - `tested`: `cargo test --lib --bins --tests --no-fail-fast --
    --test-threads=1` over a library's unit tests, a program's, and an
    integration test whose `#[should_panic]` expects the library's overflow
    check to unwind. The library's tests use a derive macro from a
    development dependency. Discover both the inline tests and the one
    in [generated.rs](workspaces/tested/calc/src/generated.rs). The
    library must report two passes and one ignored test. The integration
    test calls a helper enabled by the package's own development
    dependency. Cargo supplies the same library twice under one alias.
    What the test programs print must equal rustc's, without
    timings. The rustc build must report the declared counts for each test
    program.
- **real-graphs**: `workspaces/serde` builds serde with its derive macros
  over syn, quote and proc-macro2, and serde_json. That graph includes the
  build scripts of five of its crates. The application exercises an
  untagged enum whose derived deserializer tries a number before a label
  and rejects a boolean. The packages are the original
  crates.io archives, locked by `Cargo.lock`. Each is attributed with its
  checksum in `third_party/sources.json`. `scripts/setup_rust_src.py`
  verifies and extracts them under `obj/vendor-crates`, and the grader turns
  them into a Cargo directory source under `obj/pa45/vendor`.
- **rebuilds**: after a workspace builds, a second build must compile
  nothing. Touching each declared file must rebuild exactly the units it
  declares, and those must be exactly the units rustc's build rebuilt.
- `failures/` (**failures**): the grader changes one file of a workspace.
  - A type error in a dependency, or in a crate with a build script:
    - Cargo must stop with status 101, reporting the same unit as rustc's
      build.
    - Cargo reads the errors from your JSON diagnostics. Each error's
      primary span must name rustc's file.
  - An integration test that fails under `cargo test`: Cargo must exit with
    status 101, and the test programs' output must equal rustc's.

## Option census

This census covers rustc 1.101.0's stable command line on
`x86_64-unknown-linux-gnu`, and it places every entry in one of three
classes:
- **Same:** behave as rustc does. An option with no observable effect on the
  build, such as `-C codegen-units`, is accepted and needs nothing more.
- **Difference:** accepted, but its effect comes from LLVM, or from a
  documented choice of this stage. The note says what your compiler does
  instead.
- **Rejected:** fail with an error that names the option.

The **PA45** column lists what this assignment grades:
- **required:** Cargo sends it for a unit or one of its profile keys, or a
  person types it.
- **later:** a follow-on step implements it. Until then, reject it by name.
- **stage B:** additional object and library formats. Reject these by name for PA45.

Never accept an option silently without giving it its class's behaviour.
rustc's errors for unstable and removed options stay errors.

### Command line

| Option | Class | PA45 | Notes |
| --- | --- | --- | --- |
| input path, `-` | same | required | Build-script probes read standard input |
| `@path` | same | required | One argument per line |
| `-h`, `--help` | same | required | Your own usage text, exit status 0 |
| `-V`, `--version`, `-vV` | same | required | rustc 1.101.0's `binary`, `commit-hash`, `commit-date`, `host` and `release` lines; omit `LLVM version` |
| `-v`, `--verbose` | same | required | |
| `--cfg` | same | required | |
| `--check-cfg` | same | required | Drives the `unexpected_cfgs` lint |
| `--crate-name` | same | required | |
| `--crate-type` | same | required | See [crate types](#crate-types) |
| `--edition` | same | required | 2015, 2018, 2021, 2024; `future` is an error, as in rustc |
| `--emit` | per kind | required | See [emit kinds](#emit-kinds) |
| `--print KIND[=FILE]` | per kind | required | See [print kinds](#print-kinds). Two kinds can't have the same file |
| `-o`, `--out-dir` | same | required | |
| `--extern NAME[=PATH]` | same | required | A compiled library at `.rlib`/`.rmeta`, or a macro host at `.so`. The `priv:` and `noprelude:` modifiers are unstable errors |
| `-L [KIND=]PATH` | same | required | `framework` is an Apple-only error, as in rustc |
| `-l [KIND[:MODIFIERS]=]NAME[:RENAME]` | same | required | `static` and `dylib` with `bundle`, `verbatim`, `whole-archive` and `export-symbols` reach the host link. An `rlib` or `staticlib` contains a `static` one, except with `-bundle`. `framework` is an error, and so is `as-needed` on the stable channel |
| `--target` | same | required | Only `x86_64-unknown-linux-gnu`; reject any other tuple or target file by name |
| `--sysroot` | same | required | Your RustGM sysroot |
| `-A`, `-W`, `--force-warn`, `-D`, `-F` and long forms | same | required | Tool lints such as `clippy::` are accepted, as rustc accepts them |
| `--cap-lints` | same | required | |
| `--error-format` | same | required | `human`, `json`, `short` |
| `--json` | same | required | `diagnostic-short`, `diagnostic-rendered-ansi`, `artifacts`, `future-incompat`, `unused-externs`, `unused-externs-silent` required; `timings` later |
| `--color` | same | required | |
| `--diagnostic-width` | same | required | |
| `--test` | same | required | The generated harness of the handout's **Tests** requirement |
| `-O` | same | required | As `-C opt-level=3` |
| `-g` | same | required | As `-C debuginfo=2` |
| `-C`, `--codegen` | per setting | required | See [codegen settings](#codegen-settings) |
| `--explain` | same | later | Explain each error code you report |
| `--remap-path-prefix`, `--remap-path-scope` | same | required | Cargo passes both for the profile option `trim-paths`. `macro` and `object` cover `file!()` and panic locations, `diagnostics` covers messages, and `debuginfo` and `object` cover debug information, if you write any. `documentation` has no effect |
| `-Z` | rejected | — | Rejected by name, even with `RUSTC_BOOTSTRAP` |

### Crate types

| Type | Class | PA45 | Notes |
| --- | --- | --- | --- |
| `bin`, `lib`, `rlib`, `proc-macro` | same | required | Both library files carry checked metadata. The `.rlib` also supplies native code |
| `cdylib` | same | required | A native shared object, alone or together with `rlib` |
| `staticlib` | same | required | An archive for a C program, alone or together with the others |
| `dylib` | same | stage B | `--print=file-names` already answers for it |

### Emit kinds

| Kind | Class | PA45 | Notes |
| --- | --- | --- | --- |
| `link` | same | required | The outputs of each crate type |
| `metadata` | same | required | |
| `dep-info` | same | required | Every file read and one `# env-dep:` line per variable |
| `llvm-ir` | difference | required | A probe; it succeeds exactly when rustc's does, and the file holds your LowIR text |
| `llvm-bc` | difference | later | As `llvm-ir` |
| `obj` | same | required | The unit's object, whether or not a link or an archive takes it too |
| `asm` | rejected | — | The backend writes ELF directly and has no assembly text |
| `mir` | rejected | — | RustGM has no MIR |
| `thin-link-bitcode` | rejected | — | Unstable in rustc too |

### Print kinds

| Kind | Class | PA45 | Notes |
| --- | --- | --- | --- |
| `cfg` | same | required | Exactly the cfgs your compiler evaluates as true, after `--cfg`, `-C panic`, `-C debug-assertions`, `-C overflow-checks` and target features |
| `sysroot`, `target-libdir` | same | required | Your RustGM sysroot |
| `file-names` | same | required | Every crate type |
| `crate-name`, `split-debuginfo`, `host-tuple` | same | required | |
| `target-list` | same | required | The targets your compiler has |
| `link-args` | same | required | The host link command, as you run it. A build goes on, and a crate that needs no linker prints nothing |
| `target-cpus`, `target-features`, `code-models`, `relocation-models`, `tls-models`, `stack-protector-strategies`, `calling-conventions` | same | later | What your compiler supports: the CPUs, features and models it can honour |
| `deployment-target` | same | later | An Apple-only error, as in rustc |
| `native-static-libs` | same | required | The linker arguments that a `staticlib` needs beside it |
| `all-target-specs-json`, `backend-has-mnemonic`, `backend-has-zstd`, `check-cfg`, `crate-root-lint-levels`, `supported-crate-types`, `target-spec-json`, `target-spec-json-schema`, `wasm-proc-macro-tuple` | rejected | — | Unstable in rustc too |

### Codegen settings

| Setting | Class | PA45 | Notes |
| --- | --- | --- | --- |
| `opt-level` | difference | required | `0`–`3`, `s`, `z` pick the backend's level and the `debug-assertions` default. Apply each Cargo unit's own level when compiling its object |
| `debug-assertions`, `overflow-checks` | same | required | |
| `panic` | same | required | `unwind`, `abort` |
| `metadata`, `extra-filename` | same | required | Unit identity, symbols and output names |
| `codegen-units`, `incremental` | same | required | No observable effect |
| `rpath`, `strip`, `linker`, `link-arg`, `link-args` | same | required | The host link |
| `prefer-dynamic` | same | required | Required for procedural-macro units; elsewhere stage B |
| `debuginfo` | difference | required | Accept every value of rustc's. Nothing here looks at the debug information itself, which is for the [debug information](../../../../assignments/rust-debug-info/README.md) lesson |
| `split-debuginfo` | difference | required | Accept the setting. The information may stay in the program |
| `embed-bitcode`, `linker-plugin-lto` | difference | required | There is no bitcode; Cargo sends these for every unit and for an LTO build's dependencies |
| `embed-metadata` | difference | required | A library file always has its whole metadata; accept the setting |
| `lto` | difference | required | Accept the setting. Cross-object optimization is outside this assignment |
| `collapse-macro-debuginfo` | same | required | `no`, `external`, `yes` or a boolean. It matters to debug information alone |
| `dwarf-version` | rejected | — | There is one version |
| `jump-tables`, `no-prepopulate-passes`, `no-vectorize-loops`, `no-vectorize-slp`, `remark` | difference | later | LLVM pass controls with no effect |
| `code-model` | same | later | `small`, the default; reject other models |
| `relocation-model` | same | required | `pic`, or `static` for WebAssembly. Both are the default there, and `default` names it. Reject the other models |
| `force-frame-pointers`, `force-unwind-tables`, `no-redzone` | same | later | |
| `control-flow-guard`, `dlltool` | same | later | No effect on this target, as in rustc |
| `default-linker-libraries`, `link-dead-code`, `relro-level`, `linker-flavor`, `linker-features`, `link-self-contained` | same | later | The host link; `gcc` flavour and no self-contained runtime |
| `symbol-mangling-version` | same | later | `v0`; `legacy` and `hashed` are unstable errors |
| `target-cpu`, `target-feature` | same | required | They change `cfg(target_feature)` and what all code of the crate can use. Refuse a name that you do not know and a feature that your code cannot do without. `+crt-static` puts the C library into programs |
| `save-temps` | difference | required | Keep the object and the files that you write for the linker. There is no bitcode |
| `help`, `unsafe-allow-abi-mismatch` | same | later | |
| `llvm-args`, `passes` | rejected | — | They pass text to LLVM |
| `instrument-coverage`, `profile-generate`, `profile-use`, `profile-sample-use` | rejected | — | They need LLVM's profiling runtime |
| `ar`, `inline-threshold`, `no-stack-check`, `soft-float` | same | — | Removed options: errors, as in rustc |

### Environment

| Variable | Class | PA45 | Notes |
| --- | --- | --- | --- |
| `RUSTC_BOOTSTRAP` | same | required | `1` permits `#![feature]`; a comma-separated list permits it for the `--crate-name`s it names; `-1` keeps the stable channel |
| Variables Cargo and build scripts set | same | required | `env!` and `option_env!` read them, and dep-info records them |
| `RUST_BACKTRACE`, read by the programs built | difference | required | The hosted std is built without std's `backtrace` feature, which would add addr2line, gimli, object, miniz_oxide and adler2 to every session. A panicking program's standard error omits rustc's `note: run with RUST_BACKTRACE=1 environment variable to display a backtrace` line, and `RUST_BACKTRACE=1` prints no backtrace. Program comparisons drop that line |
