# Feature map

Every compiler capability in `urustc` maps to an active compliance suite under [validation/suite/](../validation/suite/), defined in [validation/features.toml](../validation/features.toml). Use this map to inspect C, C++, LowIR, backend, and Rust coverage or run any feature's tests directly:

```sh
python3 tools/features.py                                # list all feature names
make validation FEATURES="rust-tokens template-deduction" # run selected suites
python3 tools/features.py --course rustgm                # print Rust course order
```

A **feature** owns a test suite under `validation/suite/<feature>/`. A **lesson** under `assignments/<id>/` defines a standalone implementable contract with a scaffold and manifest. A **track** orders lessons for export. See [Component lessons](README.md) and the [Rust course guide](rustgm.md) for exports and full-course runners.

## Feature directories

<!-- features:start -->

### Preprocessing and tokens

| Feature | Origin | Coverage |
| --- | --- | --- |
| [preprocessing-tokens](../validation/suite/preprocessing-tokens/) | [PA1](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa1/README.md) | Source characters, line splicing, comments and preprocessing tokens |
| [tokens-and-literals](../validation/suite/tokens-and-literals/) | [PA2](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa2/README.md) | Token classification, literal values and string concatenation |
| [preprocessor-expressions](../validation/suite/preprocessor-expressions/) | [PA3](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa3/README.md) | Integer expressions in conditional directives |
| [macros-and-directives](../validation/suite/macros-and-directives/) | [PA4](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa4/README.md) | Macro expansion, includes, conditional inclusion and full preprocessing |

### Parsing, semantics and lowering

| Feature | Origin | Coverage |
| --- | --- | --- |
| [cpp-syntax](../validation/suite/cpp-syntax/) | [PA5](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa5/README.md) | Parsing and AST output |
| [types-and-lookup](../validation/suite/types-and-lookup/) | [PA6](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa6/README.md) | Scopes, declarations, bindings and canonical types. Optional [C++ type fact exercise](cpp-preamble/) |
| [expressions-and-calls](../validation/suite/expressions-and-calls/) | [PA7](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa7/README.md) | Conversions, initialization and overload resolution |
| [procedural-lowering](../validation/suite/procedural-lowering/) | [PA10](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa10/README.md) | Functions, control flow and globals lowered to LowIR |
| [auto-lambdas-and-range-for](../validation/suite/auto-lambdas-and-range-for/) | [PA20](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa20/README.md) | Type deduction, braced initialization, closures, structured bindings and range-for |
| [rtti-and-cleanup](../validation/suite/rtti-and-cleanup/) | [PA21](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa21/README.md) | Dynamic casts, type information, initializer lists and exception cleanup |
| [c-frontend](../validation/suite/c-frontend/) | [PA38](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa38/README.md) | C parsing, semantics, ABI and lowering |

### C++ object model

| Feature | Origin | Coverage |
| --- | --- | --- |
| [class-layout](../validation/suite/class-layout/) | [PA11](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa11/README.md) | Members, access, alignment, construction and lifetime |
| [value-semantics](../validation/suite/value-semantics/) | [PA12](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa12/README.md) | Copy, move, assignment, passing and returning objects |
| [virtual-dispatch](../validation/suite/virtual-dispatch/) | [PA13](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa13/README.md) | Virtual functions, destructors, overrides and vtables |
| [multiple-inheritance](../validation/suite/multiple-inheritance/) | [PA22](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa22/README.md) | Multiple non-virtual bases, lookup and inherited constructors |
| [virtual-inheritance](../validation/suite/virtual-inheritance/) | [PA23](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa23/README.md) | Shared bases, multiple vtables and cross-casts |

### Templates and compile-time evaluation

| Feature | Origin | Coverage |
| --- | --- | --- |
| [template-instantiation](../validation/suite/template-instantiation/) | [PA14](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa14/README.md) | Function and class templates, dependent names and instantiation |
| [template-arguments-and-packs](../validation/suite/template-arguments-and-packs/) | [PA15](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa15/README.md) | Non-type arguments, packs, explicit specializations and static assertions |
| [constant-evaluation](../validation/suite/constant-evaluation/) | [PA16](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa16/README.md) | Constant expressions and constexpr execution |
| [template-specialization](../validation/suite/template-specialization/) | [PA17](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa17/README.md) | Template declarations, ownership and specialization selection |
| [template-deduction](../validation/suite/template-deduction/) | [PA18](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa18/README.md) | Argument deduction, substitution and SFINAE |
| [template-integration](../validation/suite/template-integration/) | [PA19](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa19/README.md) | Interactions across lookup, deduction, instantiation and lowering |

### LowIR, optimization and targets

| Feature | Origin | Coverage |
| --- | --- | --- |
| [lowir](../validation/suite/lowir/) | [PA8](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa8/README.md) | Program construction, parsing, verification and canonical output |
| [lowir-optimization](../validation/suite/lowir-optimization/) | [PA33](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa33/README.md) | IR passes, function folding, optimization levels and preserved behavior |
| [machine-optimization](../validation/suite/machine-optimization/) | [PA34](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa34/README.md) | Native code quality, ABI, unwinding and debug information |
| [x86-64](../validation/suite/x86-64/) | [PA24](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa24/README.md) | LowIR to native x86-64 programs |
| [wasm32](../validation/suite/wasm32/) | [PA37](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa37/README.md) | WebAssembly objects, modules, ABI and execution |
| [aarch64](../validation/suite/aarch64/) | [PA39](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa39/README.md) | Linux and Apple Silicon code generation, ABI and linking |
| [i386-linux](../validation/suite/i386-linux/) | [PA40](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa40/README.md) | Experimental 32-bit x86 Linux backend |
| [x86_64-windows](../validation/suite/x86_64-windows/) | urustc | Experimental x86-64 Windows (MSVC) target: ABI, classes, mangling, linkage and SEH |

### ABI, toolchain and hosted C++

| Feature | Origin | Coverage |
| --- | --- | --- |
| [itanium-mangling](../validation/suite/itanium-mangling/) | [PA9](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa9/README.md) | ABI facts to C++ symbol names |
| [objects-and-linking](../validation/suite/objects-and-linking/) | [PA25](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa25/README.md) | Compile mode, separate compilation and the internal linker |
| [exception-unwinding](../validation/suite/exception-unwinding/) | [PA26](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa26/README.md) | Exception tables, unwind metadata and host runtime calls |
| [host-objects](../validation/suite/host-objects/) | [PA27](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa27/README.md) | Relocatable objects, external symbols and host linker compatibility |
| [host-cpp-abi](../validation/suite/host-cpp-abi/) | [PA28](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa28/README.md) | Mixed-compiler C++ calls, object behavior and runtime interoperation |
| [assembly](../validation/suite/assembly/) | [PA29](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa29/README.md) | Integrated assembler and inline assembly |
| [hosted-extensions](../validation/suite/hosted-extensions/) | [PA30](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa30/README.md) | Vendor syntax, builtins, intrinsics and system headers |
| [standard-header-compilation](../validation/suite/standard-header-compilation/) | [PA31](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa31/README.md) | Compiling substantial C++ standard library headers |
| [standard-header-linkage](../validation/suite/standard-header-linkage/) | [PA32](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa32/README.md) | Linking and running code emitted from headers |

### Whole-compiler checks

| Feature | Origin | Coverage |
| --- | --- | --- |
| [cppgm-bootstrap](../validation/suite/cppgm-bootstrap/) | [PA35](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa35/README.md) | Rebuilding the frozen C++ compiler and checking the result |
| [compiler-performance](../validation/suite/compiler-performance/) | [PA36](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa36/README.md) | Compiler workloads and generated code performance |

### Rust frontend

| Feature | Origin | Coverage |
| --- | --- | --- |
| [rust-tokens](../validation/suite/rust-tokens/) | [RustGM PA1](rust-tokens/course.md) | Rust 2024 source normalization, token boundaries, byte spans and diagnostics |
| [rust-literals](../validation/suite/rust-literals/) | [RustGM PA2](rust-literals/README.md) | Literals |
| [rust-token-trees](../validation/suite/rust-token-trees/) | [RustGM PA3](rust-token-trees/README.md) | Token trees and attributes |
| [rust-expressions](../validation/suite/rust-expressions/) | [RustGM PA4](rust-expressions/README.md) | Expressions and statements |
| [rust-items-and-patterns](../validation/suite/rust-items-and-patterns/) | [RustGM PA5](rust-items-and-patterns/README.md) | Items types and patterns |
| [rust-name-resolution](../validation/suite/rust-name-resolution/) | [RustGM PA6](rust-name-resolution/README.md) | Modules and names |
| [rust-macro-matching](../validation/suite/rust-macro-matching/) | [RustGM PA7](rust-macro-matching/README.md) | Macro matching |
| [rust-macro-expansion](../validation/suite/rust-macro-expansion/) | [RustGM PA8](rust-macro-expansion/README.md) | Expansion and hygiene |
| [rust-type-inference](../validation/suite/rust-type-inference/) | [RustGM PA9](rust-type-inference/README.md) | Types and inference |
| [rust-typed-bodies](../validation/suite/rust-typed-bodies/) | [RustGM PA10](rust-typed-bodies/README.md) | Typed bodies |
| [rust-procedural-lowering](../validation/suite/rust-procedural-lowering/) | [RustGM PA11](rust-procedural-lowering/README.md) | Procedural LowIR |
| [rust-aggregate-layout](../validation/suite/rust-aggregate-layout/) | [RustGM PA12](rust-aggregate-layout/README.md) | Aggregates and layout |
| [rust-pattern-matching](../validation/suite/rust-pattern-matching/) | [RustGM PA13](rust-pattern-matching/README.md) | Pattern semantics |
| [rust-moves](../validation/suite/rust-moves/) | [RustGM PA14](rust-moves/README.md) | Moves and initialization |
| [rust-lifetimes](../validation/suite/rust-lifetimes/) | [RustGM PA15](rust-lifetimes/README.md) | Lifetime contracts |
| [rust-borrow-checking](../validation/suite/rust-borrow-checking/) | [RustGM PA16](rust-borrow-checking/README.md) | Borrow checking |
| [rust-drop](../validation/suite/rust-drop/) | [RustGM PA17](rust-drop/README.md) | Destruction |
| [rust-generics](../validation/suite/rust-generics/) | [RustGM PA18](rust-generics/README.md) | Generics |
| [rust-traits](../validation/suite/rust-traits/) | [RustGM PA19](rust-traits/README.md) | Traits and methods |
| [rust-trait-solving](../validation/suite/rust-trait-solving/) | [RustGM PA20](rust-trait-solving/README.md) | Trait solving |
| [rust-generic-bounds](../validation/suite/rust-generic-bounds/) | [RustGM PA21](rust-generic-bounds/README.md) | Advanced generic relationships |
| [rust-unsized-types](../validation/suite/rust-unsized-types/) | [RustGM PA22](rust-unsized-types/README.md) | Unsized types |
| [rust-trait-objects](../validation/suite/rust-trait-objects/) | [RustGM PA23](rust-trait-objects/README.md) | Trait objects |
| [rust-closures](../validation/suite/rust-closures/) | [RustGM PA24](rust-closures/README.md) | Closures |
| [rust-constant-evaluation](../validation/suite/rust-constant-evaluation/) | [RustGM PA25](rust-constant-evaluation/README.md) | Constant evaluation |
| [rust-language-hooks](../validation/suite/rust-language-hooks/) | [RustGM PA26](rust-language-hooks/README.md) | Language and library hooks |
| [rust-unsafe-semantics](../validation/suite/rust-unsafe-semantics/) | [RustGM PA27](rust-unsafe-semantics/README.md) | Unsafe language |
| [rust-intrinsics-and-atomics](../validation/suite/rust-intrinsics-and-atomics/) | [RustGM PA28](rust-intrinsics-and-atomics/README.md) | Intrinsics and atomics |
| [rust-crate-metadata](../validation/suite/rust-crate-metadata/) | [RustGM PA29](rust-crate-metadata/README.md) | Crates and metadata |
| [rust-ffi](../validation/suite/rust-ffi/) | [RustGM PA30](rust-ffi/README.md) | Foreign interfaces |
| [rust-library-bindings](../validation/suite/rust-library-bindings/) | [RustGM PA31](rust-library-bindings/README.md) | Compiler/library bindings |
| [rust-core-bootstrap](../validation/suite/rust-core-bootstrap/) | [RustGM PA32](rust-core-bootstrap/README.md) | Pinned core bootstrap |
| [rust-alloc-bootstrap](../validation/suite/rust-alloc-bootstrap/) | [RustGM PA33](rust-alloc-bootstrap/README.md) | Allocator and alloc bootstrap |
| [rust-crate-builds](../validation/suite/rust-crate-builds/) | [RustGM PA34](rust-crate-builds/README.md) | Edition and crate build integration |
| [rust-std-bootstrap](../validation/suite/rust-std-bootstrap/) | [RustGM PA35](rust-std-bootstrap/README.md) | Std and platform bootstrap |
| [rust-build-scripts](../validation/suite/rust-build-scripts/) | [RustGM PA36](rust-build-scripts/README.md) | Build scripts |
| [rust-upstream-crates](../validation/suite/rust-upstream-crates/) | [RustGM PA37](rust-upstream-crates/README.md) | Upstream crate acceptance |
| [rust-proc-macro-host](../validation/suite/rust-proc-macro-host/) | [RustGM PA38](rust-proc-macro-host/README.md) | Procedural macro hosts |
| [rust-derive-and-attributes](../validation/suite/rust-derive-and-attributes/) | [RustGM PA39](rust-derive-and-attributes/README.md) | Derive and attribute macros |
| [rust-panic-unwinding](../validation/suite/rust-panic-unwinding/) | [RustGM PA40](rust-panic-unwinding/README.md) | Panic and unwinding |
| [rust-editions](../validation/suite/rust-editions/) | [RustGM PA41](rust-editions/README.md) | Edition and attribute closure |
| [rust-target-features](../validation/suite/rust-target-features/) | [RustGM PA42](rust-target-features/README.md) | Target-specific closure |
| [rust-async-lowering](../validation/suite/rust-async-lowering/) | [RustGM PA43](rust-async-lowering/README.md) | Async lowering |
| [rust-async-ownership](../validation/suite/rust-async-ownership/) | [RustGM PA44](rust-async-ownership/README.md) | Async ownership |
| [rust-cargo-builds](../validation/suite/rust-cargo-builds/) | [RustGM PA45](rust-cargo-builds/README.md) | Cargo builds |
| [rust-incremental-builds](../validation/suite/rust-incremental-builds/) | [urustc](rust-incremental-builds/README.md) | Incremental builds |
| [rust-debug-info](../validation/suite/rust-debug-info/) | [urustc](rust-debug-info/README.md) | Debug information |
| [rust-aarch64](../validation/suite/rust-aarch64/) | [urustc](rust-aarch64/README.md) | Rust for Arm64 Linux |
| [rust-wasi](../validation/suite/rust-wasi/) | [urustc](rust-wasi/README.md) | Rust for WASI |
| [rust-macos](../validation/suite/rust-macos/) | [urustc](rust-macos/README.md) | Rust for macOS |
| [rust-windows](../validation/suite/rust-windows/) | [urustc](rust-windows/README.md) | Rust for Windows |
| [rust-frontend-acceptance](../validation/suite/rust-frontend-acceptance/) | [RustGM PA46](rust-frontend-acceptance/README.md) | Frontend acceptance and self-hosting |

<!-- features:end -->

## Lesson dependencies

Standalone lessons decouple a single compiler component from the rest of the workspace via `lesson.toml`. For example, [utf8-decode/lesson.toml](utf8-decode/lesson.toml) declares:

```toml
id = "utf8-decode"
implements = ["utf8-decode"]
editable = ["src/decode.rs"]
supplied = ["utf8-api", "utf8-cases"]
integration = ["preprocessing-tokens"]
test = "cargo test --offline --locked"
```

- **`editable`** names the file(s) the implementer writes; tests fail when the stub is untouched.
- **`supplied`** pulls in only the reviewed support modules required to compile and run the contract offline, without leaking solved code from other stages.
- **`integration`** names the full-compiler feature suites run after reintegrating the implementation into `urustc`.

One feature suite can back multiple lessons (for example, `aarch64` covers ABI classification, function codegen, and object emission—see [aarch64.md](aarch64.md)), and a lesson can cherry-pick cases across overlapping feature groups while keeping a single copy of each test in `validation/suite/`.

To export a single lesson or ordered track, see [Export a track](README.md#export-a-track). To print the C++ or Rust course index in original teaching order, run `python3 tools/features.py --course` or `python3 tools/features.py --course rustgm`.
