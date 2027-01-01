# Crates and metadata

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-crate-metadata/tests/) · [415 cases](../../validation/suite/rust-crate-metadata/tests/manifest.json)

Build on [rust-generics](../rust-generics/README.md) to compile libraries and consume their
typed declarations and generic bodies in a separate client. Use Rust 1.101.0,
edition 2024, on Linux x86-64 with checked arithmetic and aborting panics.

[The rust-crate-metadata manifest](../../validation/suite/rust-crate-metadata/tests/manifest.json) lists the graded cases. Start with
the declaration artifacts, then use the same crate boundary for executable
generic bodies. [rust-core-bootstrap](../rust-core-bootstrap/README.md) uses this mechanism to build and
consume the original `core` crate.

## Provider and consumer contracts

- Give each provider a crate identity from its name and disambiguator. Two
  crates with the same name can define distinct declarations and symbols.
  Imports, aliases, and re-exports preserve the original definition identity
  and symbol. An extern alias is a name in the client, not the provider's
  identity. When [two glob imports](../../validation/suite/rust-crate-metadata/tests/spec/extern-globs/same.rs) bring
  in the same crate root through a local `extern crate` and a re-export,
  the name is unambiguous. Changing the disambiguator on one path
  [makes the same use ambiguous](../../validation/suite/rust-crate-metadata/tests/spec/extern-globs/distinct.rs).
  A symbol names all that the definition is in, functions too. Two functions may
  [each declare a `mod table`](../../validation/suite/rust-crate-metadata/tests/spec/hosted-modules-in-functions/main.rs)
  with a static `WEIGHTS`, and neither is the crate's own `table::WEIGHTS`.
- Keep the defining crate of `$crate` when parsing the arguments of an
  eager builtin in an exported macro. In [this client](../../validation/suite/rust-crate-metadata/tests/spec/eager-arguments/accepted.rs),
  `concat!` must resolve the nested `$crate::label!()` in the provider
  even though the client exports its own `label!`. A helper
  [available only in the client](../../validation/suite/rust-crate-metadata/tests/spec/eager-arguments/reject.rs)
  cannot satisfy a provider's `$crate` path.
- [`#[macro_use] extern crate shapes;`](../../validation/suite/rust-crate-metadata/tests/spec/hosted-macros-that-macro-use-finds/main.rs)
  finds the macros at the root of `shapes`, and they hide the standard library's
  of the same name. That includes what the root imports for itself with
  `use units::square;`, so publish such imports of another crate's macros, marked
  as private. No path and no `#[macro_use(square)]` finds them. Their use is the lint
  `private_macro_use`, denied by default. Published crates rely on it all the same,
  since Cargo caps the lints of dependencies.
- An exported macro can come from another macro, so its rules stand nowhere in
  the source as a whole. If you store their text for the client, write
  [the documentation comments](../../validation/suite/rust-crate-metadata/tests/spec/hosted-documented-macros-of-macros/main.rs)
  in them too, and end the line behind a `///` or `//!`. Otherwise the code that
  follows becomes part of the comment.
- Resolve visible declarations through the provider's published namespace.
  Keep public bindings independent of their targets' defining paths. A private
  layout can be required by a public signature without making the private
  name or fields accessible. A private method of a published type, an enum
  or a primitive type as well as a struct, takes no part in a client's method
  call: [a trait's method of that name](../../validation/suite/rust-crate-metadata/tests/spec/hosted-private-library-methods/main.rs)
  applies, and without one [the call is rejected](../../validation/suite/rust-crate-metadata/tests/spec/hosted-private-library-method-reject/main.rs).
  A client reaches an implementation if it can name the trait and the type that
  it is for, whatever their arguments. `Request::new()` of `impl Request<Unset>`
  infers `Unset`, which [may be private](../../validation/suite/rust-crate-metadata/tests/spec/hosted-impls-over-private-arguments/main.rs).
  A public unnamed re-export such as
  `pub use crate::Trait as _;` binds no name but is part of its module's
  namespace: a client's glob of that module brings the trait into scope for
  method calls ([tests](../../validation/suite/rust-crate-metadata/tests/spec/anonymous-reexports/)).
  Many client modules may privately import the same provider with
  `use provider::*;`. Share the published names across those modules.
  Each module still applies its own visibility and shadowing rules, and
  its trait methods must remain available to method lookup
  ([names](../../validation/suite/rust-crate-metadata/tests/spec/public-names/shared-globs.rs),
  [methods](../../validation/suite/rust-crate-metadata/tests/spec/anonymous-reexports/shared-client.rs),
  [many consumers](../../validation/suite/rust-crate-metadata/tests/spec/public-names/catalog-client.rs)).
- Resolve [a qualified variant pattern](../../validation/suite/rust-crate-metadata/tests/spec/qualified-pattern/client.rs)
  through a renamed external crate and a re-exported enum. Keep the
  provider's identity when a macro supplies the type and variant.
  A [different generic argument](../../validation/suite/rust-crate-metadata/tests/spec/qualified-pattern/argument.rs)
  still changes the enum type even if the variant has no fields.
- Publish public methods of [`impl dyn Value`](../../validation/suite/rust-crate-metadata/tests/spec/dyn-inherent/provider.rs)
  under the trait that identifies the object type. A separate client can
  [call the generic associated function](../../validation/suite/rust-crate-metadata/tests/spec/dyn-inherent/associated.rs)
  or [call an inherent method on a reference](../../validation/suite/rust-crate-metadata/tests/spec/dyn-inherent/receiver.rs).
  Keep the trait's own methods available for virtual dispatch.
- Export typed signatures, scalar bits, and the required nominal and array
  facts after checking the provider. Reconstruct those facts in a fresh
  consumer. Carry evaluated array lengths and enum discriminants with their
  types and variant declarations. A fresh client can cast an eligible
  imported enum directly to an integer. Preserve checked cast eligibility,
  field privacy, canonical type identities, and use-site obligations.
  Record with a constant whether its value [needs a drop](../../validation/suite/rust-crate-metadata/tests/spec/hosted-imported-constants-that-drop/main.rs).
  A type with a destructor does not decide it: `None` of an `Option<String>` has
  nothing to drop, so a client may borrow the constant for `'static`.
  Record the value of the whole initializer. A [block inside it](../../validation/suite/rust-crate-metadata/tests/spec/hosted-constants-around-inline-blocks/records.rs),
  as in `const { 20 } + 3`, is a constant of its own, and `offset_of!` expands to
  one.
  A field's type can be a [projection that names a lifetime](../../validation/suite/rust-crate-metadata/tests/spec/hosted-imported-projected-fields/main.rs).
  Export it with that lifetime, or a client could keep the field's borrow
  for longer than its value lives.
  A constant's value travels with the data it refers to, as rustc encodes a
  constant's allocations. A reference to a trait object keeps its referent's
  concrete type, and a client that copies the value emits the virtual tables
  it points to ([tests](../../validation/suite/rust-crate-metadata/tests/spec/object-references/)).
  A [zero-byte reference](../../validation/suite/rust-crate-metadata/tests/spec/numeric-slice-constants/views.rs)
  can have an integer address and no backing allocation. Preserve that
  address and the count when an array becomes a slice. The
  [client](../../validation/suite/rust-crate-metadata/tests/spec/numeric-slice-constants/client.rs) checks the count
  during constant evaluation and again at run time. Validate the imported
  address, alignment and extent under the same rules as in rust-unsafe-semantics. A shared
  reference still [cannot become mutable](../../validation/suite/rust-crate-metadata/tests/spec/numeric-slice-constants/mutable.rs).
  In a [constant table](../../validation/suite/rust-crate-metadata/tests/spec/borrowed-slice-fields/rows.rs),
  a borrowed slice may contain records with the enclosing record's
  lifetime. Preserve its backing array and length when exporting the
  table. A fresh client can use the elements in a
  [constant](../../validation/suite/rust-crate-metadata/tests/spec/borrowed-slice-fields/constant.rs) or
  [at runtime](../../validation/suite/rust-crate-metadata/tests/spec/borrowed-slice-fields/client.rs).
  A [different enum](../../validation/suite/rust-crate-metadata/tests/spec/borrowed-slice-fields/other.rs) with
  identical fields is still a different type, and a shared slice cannot
  [become mutable](../../validation/suite/rust-crate-metadata/tests/spec/borrowed-slice-fields/mutable.rs).
  A [table of phrases](../../validation/suite/rust-crate-metadata/tests/spec/nested-slices/words.rs) can contain
  borrowed slices of different lengths. Preserve the backing array and
  references at each level so a [client](../../validation/suite/rust-crate-metadata/tests/spec/nested-slices/read.rs)
  can match the individual strings. Lifetimes in a field declaration
  and a constant may differ. The [array length](../../validation/suite/rust-crate-metadata/tests/spec/nested-slices/length.rs)
  and [borrow permission](../../validation/suite/rust-crate-metadata/tests/spec/nested-slices/permission.rs) must still agree.
  If a provider's `const fn` erases a reference to a client's function
  pointer, the client must emit both the function and the virtual table
  needed to call it ([example](../../validation/suite/rust-crate-metadata/tests/spec/erased-function-constant/client.rs)).
  Preserve tuple struct and enum variant constructors stored as function
  pointers in [constants](../../validation/suite/rust-crate-metadata/tests/spec/constructor-callbacks/construct.rs) or
  [static records](../../validation/suite/rust-crate-metadata/tests/spec/constructor-callbacks/client.rs). A client can
  copy the pointer in a constant initializer and call it at run time.
  [Calling the pointer during constant evaluation](../../validation/suite/rust-crate-metadata/tests/spec/constructor-callbacks/reject-const-call.rs)
  is still an error.
  Keep a shared copy of each imported product graph during constant
  evaluation. [Updating local copies of large arrays](../../validation/suite/rust-crate-metadata/tests/spec/imported-products/copy.rs)
  must leave the published values unchanged. Bound storage for the imported
  values and their copies by the number of distinct graph nodes and explicit
  field edges. A compact repeat adds no allowance for its expanded length.
  Reading the same constant again adds no allowance.
- Validate artifact headers, versions, dependency identities, and table bounds
  before using metadata. Preserve dependency identities and fail clearly on
  missing, truncated, or incompatible metadata. Use deterministic artifact and
  LowIR output. Each provider retains its private executable instances.
- A direct `--extern ALIAS=FILE` adds a visible alias and makes the artifact
  available. `--dependency-metadata FILE` supplies a transitive artifact while
  leaving its name out of the client's extern prelude. Native linking still
  includes all of the graph's object producers.

## Generic and provided bodies

Serialize the checked typed body templates a client may need to instantiate
or evaluate, including the declarations, types, constants and private
dependencies those bodies refer to. Serialize the compiler's own typed IR
through one shared, versioned representation rather than maintaining a parallel
metadata-only IR. Give every declaration, closure, anonymous or inline `const`
block, and body a stable `(crate, ordinal)` identity and remap those identities
into the fresh client's tables. Nested items keep their lexical owners even
when the provider has already evaluated an enclosing constant or static
initializer, while their names stay outside the crate's published namespace.

Design the artifact and reader so separate compilation scales to `core`:

- **Decode lazily on demand.** Separate lightweight export and header tables
  from indexed body, closure, inline-constant, and impl payloads so a consumer
  only decodes and remaps items demanded by name resolution, trait selection,
  constant evaluation, or monomorphization. Scale the storage allowance with
  the number of distinct bodies decoded, subject to an overall limit.
  Reusing a template at a second type adds no decoding allowance
  ([template storage](../../validation/suite/rust-crate-metadata/tests/spec/template-storage/)).
  A trait implementation counts although nothing has read it: one for
  [a type that the client never names](../../validation/suite/rust-crate-metadata/tests/spec/hosted-unnamed-implementation-type/main.rs)
  applies to a value of that type, and it keeps an inferred argument
  [ambiguous](../../validation/suite/rust-crate-metadata/tests/spec/hosted-several-implementation-types-reject/main.rs).
  Likewise a trait object's table needs the library trait's
  [default methods](../../validation/suite/rust-crate-metadata/tests/spec/hosted-unnamed-default-method/main.rs)
  that no code of the client names.
- **Trust producer-proved templates on read.** Validate wire framing, version
  and target compatibility, dependency crate identities, and index bounds when
  admitting an artifact. Do not re-run the provider's borrow, region, loan,
  exhaustiveness, coherence, or template body proofs on every import; put deep
  artifact re-verification behind an opt-in self-check mode for testing. Run
  only client-dependent checks (use-site nominal where-clauses, visibility and
  stability, concrete dispatch, and drop elaboration) when instantiating a
  demanded body.
- **Keep post-resolution logic source-independent.** Key `TypeId` identities,
  constant evaluation, intrinsic recognition, compiler shims, and lowering off
  uniform local-or-imported item identities rather than local AST nodes. The
  client has the artifact and the provider's native output and instantiates
  bodies without reopening the provider's Rust source.
  A type has one `TypeId` in every crate of a program, and no two types share
  one. Take an object type's associated types and auto traits in an order that
  every crate computes alike, and a closure or an `async` block with the crate
  that declares it
  ([test](../../validation/suite/rust-crate-metadata/tests/spec/hosted-shared-type-identities/)).
  Lifetimes count only where a type's own binder declares them. The names and
  the order in the binder tell nothing apart, but `for<'a> fn(&'a str) -> &'a str`
  is not `for<'a> fn(&'a str) -> &'static str`: if `Any` took one for the other, a
  borrowed result would outlive its input. Code generation, which erases
  lifetimes, must keep these types apart as well
  ([test](../../validation/suite/rust-crate-metadata/tests/spec/hosted-bound-lifetime-identities/)).
  [Three more places](../../validation/suite/rust-crate-metadata/tests/spec/hosted-projected-lifetime-identities/)
  where one is easily lost: a result such as `<T as Pick<'a>>::Out`, whose value
  is only known in an instance, an equality of an object type, and a type so
  large that you would rather not list each place. A second crate may number the
  associated types of an object's equalities
  [in another order](../../validation/suite/rust-cargo-builds/tests/direct/compiled/use_pipes.rs).
- **Carry the full generic and callable frame.** Record early-bound versus
  late-bound lifetimes and distinguish impl- or trait-captured lifetimes from a
  method's own lifetimes so concrete dispatch reconstructs method arguments
  accurately. Keep the order in which a function declares its own lifetimes when
  its signature names them in another one: lifetime arguments and an
  implementation in another crate follow the
  [declaration](../../validation/suite/rust-crate-metadata/tests/spec/hosted-lifetime-declaration-order/).
  Preserve const parameter types and defaults, calling conventions
  (`Rust`, `rust-call`, `C`, `C-unwind`, `unadjusted`), `#[track_caller]`
  policies, and field templates needed to normalize associated-type projections
  on concrete aggregates without forcing uninstantiated types behind raw
  pointers or references.
  A const argument can be a struct with fields, as in the library's
  `TransmuteFrom<_, { Assume::SAFETY }>`. Publish its variant and the value of
  each field. The bound of a [method that only the lookup meets](../../validation/suite/rust-crate-metadata/tests/spec/hosted-trait-beside-a-library-method/main.rs)
  is enough to need it. The type of the value can
  [be generic](../../validation/suite/rust-crate-metadata/tests/spec/hosted-aggregate-const-arguments/):
  declare its parameters before those of the item whose parameter has it.

Publish each `impl Trait` result, and the future of each `async fn`, as an
opaque declaration with its bounds, its captures and its hidden type. A
[client](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-opaque-results/main.rs)
type-checks against the declaration. It [cannot use the hidden type](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-opaque-type-reject/main.rs),
and the result [keeps every captured loan](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-opaque-loan-reject/main.rs).
The hidden type can [bind lifetimes of its own](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-opaque-pointers/main.rs),
as `for<'r> fn(&'r u8)` does. Publish it with its binders: the client gives
the captured lifetimes to the other regions only.
A lifetime in a function pointer is one of those others
[if the pointer does not bind it](../../validation/suite/rust-crate-metadata/tests/spec/hosted-function-pointers-in-hidden-types/main.rs).
In `Map<Iter<'s, T>, fn(&'s T) -> usize>`, both `'s` are that of the borrowed
receiver.
Read the hidden type for auto traits such as `Send`, and again for layout,
drop glue and calls once the client's bodies are checked. It may name a type
that the client cannot, or the result of another library's function.
An instance of a library's generic function
[needs it too](../../validation/suite/rust-crate-metadata/tests/spec/hosted-opaque-results-in-templates/main.rs),
even if the client's own code names no opaque type.
If such an instance calls a trait's provided method, it needs the type that
[the implementation's own method](../../validation/suite/rust-crate-metadata/tests/spec/hosted-overridden-opaque-results/main.rs)
hides. When you read a provided method later than the implementations, connect
it with those already read. Otherwise the instance calls the implementation's
method and treats its result as the type that the trait's body hides.

Publish the [lifetime bounds of a declaration](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-lifetime-bounds/main.rs)
even if it has no lifetime parameter, as `struct Kept<T: 'static>(T)`. The
client must reject `Kept(&number)` for a short borrow. Publish the bounds that
the constraints of a trait's supertraits and associated types write as well.

A closure can reach a client without the function that declares it: in the
hidden type of another function's result, or in a small body into which the
provider expanded a call. The closure's body still reads the constant
parameters of its function
([test](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-closures-over-constants/)).
Restore them with the closure's type, not only when the client declares the
function.

Publish `#[must_use]` and its message for a trait too, not only for functions,
structs and enums. A client that [discards](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-must-use-trait-reject/main.rs)
an `impl Trait` result gets the lint of the trait. Only the bounds of the value
itself count: [`impl Service<Answer: Future>`](../../validation/suite/rust-crate-metadata/tests/spec/hosted-results-to-use/main.rs)
is no future.

When an imported function declares legacy const argument positions, a direct
call without explicit generic arguments evaluates the marked operands as
const arguments. Runtime operands evaluate in source order.

An imported impl can declare parameters that only an associated equality in
its bounds determines, as `W` and `N` in
`impl<W: Copy, const N: usize, G: Generator<Output = [W; N]>> Blocks<G>`.
A client's method call infers them as it would for a local impl: normalize the
client's `<G as Generator>::Output` and match it with `[W; N]`. Reading the
impl must restore what that inference needs, even though the provider already
proved the impl well formed
([tests](../../validation/suite/rust-crate-metadata/tests/spec/projected-inherent-parameters/)).

An object of an imported trait keeps the associated types that the trait's
supertraits fix, as in `trait Numbers: Iterator<Item = u32>`. Restore these
equalities with the supertraits: `dyn Numbers` needs no `Item` of its own
([example](../../validation/suite/rust-crate-metadata/tests/spec/hosted-imported-object-outputs/main.rs)).
A bound in a [`where Self:` clause](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-self-clauses/main.rs)
of the trait is a supertrait too.
A bound on [an associated type of a supertrait](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-bounds-on-supertrait-items/main.rs)
is not. `trait Stored: File<Medium: Medium>` makes every `F::Medium` a `Medium`,
not `F` itself. Publish with each clause what it is about.

Publish everything else a trait requires as well: the bounds on its parameters,
as in `trait Report<T: Debug>`, and its `where` clauses on other types. A
client's impl must meet them and the supertraits, just as for a local trait. It
rejects without the [supertrait](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-supertrait-reject/main.rs),
with another [associated type](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-supertrait-output-reject/main.rs)
than the supertrait fixes, or with an [argument](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-trait-argument-reject/main.rs)
that lacks the bound. An [impl that meets them](../../validation/suite/rust-crate-metadata/tests/spec/hosted-library-trait-requirements/main.rs)
may do so only under its own bounds.

A function without type parameters can have a where-clause that never holds, as
`for<'a> Borrowed<'a, Self>: Copies<Self>` for a `Self` that is not `Clone`. Its
body may then call a method that does not exist. Check the body under the
clause, but [generate no code for the function](../../validation/suite/rust-crate-metadata/tests/spec/hosted-functions-that-cannot-be-called/main.rs),
since nothing can call it.

An imported alias can project from its own parameters, as crypto-common's
`Block<B> = Array<u8, <B as BlockSizeUser>::BlockSize>`. Its provider cannot
normalize that projection, because only a use names `B`. Apply it as a local
alias: prove `Core: BlockSizeUser` at the use and normalize, so `Block<Core>`
is `Array<u8, N>` for the `N` that `Core`'s impl names, in signatures, fields,
impls of the provider's traits and calls of its generic functions. A different type rejects (E0308), and so does an
argument without the impl (E0277)
(`tests/spec/imported-projection-aliases/`).

Coherence treats an imported `#[fundamental]` trait like a local one. Its
provider cannot add an implementation for an existing type without a breaking
change, so a missing `u8: Marker` or `&u8: Marker` separates a client's impl
headers even though the client owns neither the type nor the trait; core's
`Fn` traits are fundamental in the same way. An ordinary imported trait makes
no such promise ([tests](../../validation/suite/rust-crate-metadata/tests/spec/fundamental-absence/)).

Start with small crate graphs that combine features already implemented in
earlier assignments. Check a generic call at multiple concrete types, a
provided trait method and an imported const call. Link and run the runtime
clients. Check reproducible artifacts and reject incompatible metadata and
invalid client arguments. As later assignments add language features, extend
the same representation for any new facts a separate client needs.

A transported definition keeps its provider identity. A Rust specialization
emitted by a client has a body index local to that unit. Give that definition
internal binding, including when an address is taken. Keep ordinary exported
entry points linkable by their specified names. A useful test links two
clients that choose different const arguments at the same local index and
checks both results. Silently selecting either body for both calls is wrong.

Repeat this link with a closure from a generic provider body. Then try a
provided method with a provider-side override. Call both clients through
distinct exported entry points and check each result. A successful link
alone can hide an accidental choice of the other client's specialization.

A [generic function](../../validation/suite/rust-crate-metadata/tests/spec/opaque-call-arguments/provider.rs)
can call a closure returned as `impl Fn` by one of its private helpers.
The closure's captured environment adds a receiver at specialization.
Keep the argument list and the signature in agreement when you publish
and read the body. In particular, the receiver must never displace the
last written argument. The [client](../../validation/suite/rust-crate-metadata/tests/spec/opaque-call-arguments/client.rs)
checks two instances with different captures and arguments.

A [borrow of an imported constant](../../validation/suite/rust-crate-metadata/tests/spec/promoted-array/client.rs)
can need the initializer even when its type and size are already known.
When deciding whether to promote the borrow, load the selected initializer
and check the same conditions as for a local constant. The type may have a `Cell`
in a variant that [the constant doesn't hold](../../validation/suite/rust-crate-metadata/tests/spec/hosted-empty-values-of-cells/main.rs).
Ask the value then, and follow it through the other constants that define it,
associated ones too.
If you optimize the bodies that you publish, keep
[the call in a promoted `&ptr::null_mut()`](../../validation/suite/rust-crate-metadata/tests/spec/hosted-promoted-calls-in-templates/main.rs).
The client evaluates the borrow again. It knows which functions may be called
there, and would not recognize the code that `null_mut` consists of.

Preserve a trait's stable `diagnostic::on_unimplemented` message, label
and notes through export. Resolve placeholders against the client's
actual type and const arguments. The [missing implementation](../../validation/suite/rust-crate-metadata/tests/spec/imported-requirements/missing.rs)
must report `STABLE u32`, just as the [local case](../../validation/suite/rust-traits/tests/spec/trait-diagnostics/diagnostic-stable-selected.rs)
does. Check the [satisfying client](../../validation/suite/rust-crate-metadata/tests/spec/imported-requirements/satisfied.rs)
and read the same provider's promoted nonzero constant and union-derived
array length in fresh clients.

## Build and run a crate graph

The [scalar client](../../validation/suite/rust-crate-metadata/tests/spec/scalar/client.rs) links two providers named
`shared` with different disambiguators. The second provider calls the first.
Build your compiler, then run these commands from the repository root. Its
[tools](../rustgm.md#running-tests) compile the LowIR.

```sh
compiler="$RUST_COMPILER"
src=validation/suite/rust-crate-metadata/tests/spec/scalar
out=target/rust-crate-metadata
mkdir -p "$out"

"$compiler" --emit-lowir --crate-type=lib --crate-name shared \
    --crate-disambiguator first --metadata-output "$out/first.rgm" \
    -o "$out/first.lowir" "$src/first.rs"
"$compiler" --emit-lowir --crate-type=lib --crate-name shared \
    --crate-disambiguator second --extern "one=$out/first.rgm" \
    --metadata-output "$out/second.rgm" -o "$out/second.lowir" "$src/second.rs"
"$compiler" --emit-lowir --extern "one=$out/first.rgm" --extern "two=$out/second.rgm" \
    -o "$out/client.lowir" "$src/client.rs"
for unit in first second client; do
    "$BIN_DIR/urc" -O0 -c "$out/$unit.lowir" -o "$out/$unit.o"
done
cc "$out/first.o" "$out/second.o" "$out/client.o" -lm -o "$out/client"
"$out/client"
```

The client checks its results and exits 0. The provider files are inputs to
the client's source checks. Their LowIR units are inputs to the native link.

A client may take its entry from a provider, with `pub use tool::run as main;`.
Everything that `main` has to satisfy holds for that function, but its source
is not there to look at. Check its record: it has no type or const parameters,
no predicates and no `#[track_caller]`. Normalize its result before you look
for the implementation of `Termination`
([test](../../validation/suite/rust-crate-metadata/tests/spec/hosted-entry-of-another-crate/main.rs)).

## Run the tests

When a constant contains a reference, compare a direct read in the
provider with a read by a separately compiled client. Verify the
referenced allocation's bytes and offset as well as the value's type.

Run the rust-crate-metadata test target from the repository root.

```sh
make validation FEATURES=rust-crate-metadata
```

The runner builds the providers declared by each case's `crates` list in
dependency order. It passes the case's `externs` aliases and any transitive
metadata to the consumer. For executable cases the student grader links the
provider and consumer LowIR and checks the program's declared behavior.
It compares object-only LowIR, compiler diagnostics and status exactly.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
