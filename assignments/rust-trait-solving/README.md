# Trait solving

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-trait-solving/tests/) · [2,056 cases](../../validation/suite/rust-trait-solving/tests/manifest.json)

Build on [rust-traits](../rust-traits/README.md) to resolve associated items, normalize
types, and check the coherence of trait implementations. Use Rust 1.101.0,
edition 2024, on Linux x86-64 with aborting panics, checked arithmetic,
and disabled debug assertions.

## Required implementation

rust-traits supplies trait identities, methods, dispatch and basic bounds. rust-trait-solving completes
associated items, normalized trait obligations and coherence using that machinery.
An inventory entry or a matching impl header alone never proves an operation valid.

### Associated types and their contracts

Support required associated type declarations and their implementation definitions,
qualified projections such as `<T as Trait<Args>>::Item`, and unambiguous shorthand
paths. Validate member identity, visibility, arity and complete mixed arguments;
the same member name in another trait does not supply evidence. Check missing,
extra and conflicting definitions even when no executable root uses the impl.

Retain result bounds separately from assumptions about Self and the trait's inputs.
Support the profile's Sized, Copy, Clone, user-trait and outlives requirements,
including inherited contracts and associated equalities. An impl must establish
the promised result under its actual parameter environment. A caller can use that
promise only after proving the parent trait application. A requirement on an
associated result does not imply the same requirement on its inputs.

A read copies or moves by the whole condition of the type's `Copy` impl, not by
its parameters' own bounds. With `impl<T> Copy for Window<T> where [T; 2]: Copy`,
prove `[T; 2]: Copy` for each `Window<T>` that is read:
[`Window<char>` copies](../../validation/suite/rust-trait-solving/tests/spec/hosted-copy-under-composite-bounds/main.rs)
and [`Window<String>` moves](../../validation/suite/rust-trait-solving/tests/spec/hosted-copy-under-composite-bounds-reject/main.rs).

Normalize each element of a composite result before checking its storage.
For [`type Result = (T::Out, u16)`](../../validation/suite/rust-trait-solving/tests/spec/associated-types/equality-formation/tuple-result.rs),
the impl's `T: Slot<Out = u8>` proves that the first element is sized
and that the pair is `Copy`. If `Slot` allows unsized outputs,
[`T: Slot` alone](../../validation/suite/rust-trait-solving/tests/spec/associated-types/equality-formation/tuple-result-unproved.rs)
leaves the first element's size unproved.

Check the types written in [associated equalities](../../validation/suite/rust-trait-solving/tests/spec/associated-types/sibling-borrow.rs)
at the declaration. In `type View: Values<Item = &'static Self::Word>`,
the reference requires [`Self::Word: 'static`](../../validation/suite/rust-trait-solving/tests/spec/associated-types/sibling-borrow-reject.rs)
even when the trait has no implementations.
What the trait declares of its other associated types is known there, with all
that it implies. In `type First: Curve<Base = <Self::Second as Group>::Scalar>`,
the bound `type Second: Curve` [proves `Second: Group`](../../validation/suite/rust-trait-solving/tests/spec/hosted-bounds-that-name-sibling-members/main.rs)
if `Group` is a supertrait of `Curve`.

The same check applies to a [function's own bounds](../../validation/suite/rust-trait-solving/tests/spec/associated-types/equality-formation/unbounded.rs).
For `View<Item = &'static U>`, prove
[`U: 'static`](../../validation/suite/rust-trait-solving/tests/spec/associated-types/equality-formation/static.rs) from
the function's premises. Normalize [sibling projections](../../validation/suite/rust-trait-solving/tests/spec/associated-types/equality-formation/sibling.rs)
with known equalities before checking references or nested types such as
[`Packet<Self::Word>`](../../validation/suite/rust-trait-solving/tests/spec/associated-types/equality-formation/copy.rs).
A reference to a [container of projected values](../../validation/suite/rust-trait-solving/tests/spec/associated-types/equality-formation/projected-borrow.rs)
can lend a value for the lifetime of that borrow.

In a [default method](../../validation/suite/rust-trait-solving/tests/spec/projections/member-promise/), a declaration
`type Entry: Row<Item = T>` lets a bound on `<Self::Entry as Row>::Item`
supply that same bound on `T`. Use it when looking up methods on `T`.
It gives no permission to call those methods on another parameter.

A callee type parameter that only an associated equality determines, as `U` in
`fn record<M, U>(m: &M) where M: Measure<Unit = U>`, is inferred at each call
from the normal form of `<M as Measure>::Unit`, through the caller's premise or
the selected implementation, even when the call's result is already known. A
parameter inside a structured result, as `E` in `Item = &'a Pair<E>`, `[E; 2]`
or `(E, u8)`, is fixed by unifying that structure with the normal form.
Equalities chain: the subject of one may be a parameter that another fixes, as
`G` in `P: Elem<Item = G>, G: Elem<Item = Opt<N>>`, in either clause order. The
projection's inputs may name the call's own lifetime arguments, as `'b` in
`F: Call<&'b u8, Out = X>`, or another projection, as in
`F: Call<Self::Output, Out = X>`. A caller premise normalizes every application
whose parent trait it proves: matching it equates the call's lifetimes with the
premise's, and those equalities remain region obligations of the call. The
inferred argument must still meet the callee's other bounds, and one parameter
cannot take two distinct caller results
(`tests/spec/projections/equality-arguments/`).

A clause about [a projection at one lifetime](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-at-one-lifetime/main.rs)
is a premise for that lifetime alone. Under
`<T as Lend<'static>>::Item: Display`, showing a `<T as Lend<'x>>::Item` needs
`'x == 'static`. The bounds that the trait declares, as in `type Item: Clone`,
hold for every lifetime. Tell the two apart when a premise matches a goal.

A path can pass through such a type without writing the lifetimes of its trait.
Under `T: Shelf<'a, 'b>`, where `type Book: Read<'a, 'b>`,
[each of `T::Book::read`, `<T::Book>::read` and `<T::Book as Read>::read`](../../validation/suite/rust-trait-solving/tests/spec/hosted-lifetimes-of-a-members-bounds/main.rs)
is the trait's function at the caller's `'a` and `'b`. If you leave them open at
the use, safe code can read a string after it was freed.

Two clauses that are [apart in their lifetimes alone](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-apart-in-lifetimes/main.rs),
like `T: Read<'a> + Read<'b>`, leave each other's goals undecided, and the
declaration is an error. Compare clauses in normal form and with their
supertraits; a method's stand beside those of its impl or trait. A clause for
all lifetimes (`for<'x> T: Read<'x>`) is no such goal, but it answers those of
the others. Two of them are an error only at a use that both answer. `Sized`,
and an auto trait that an associated type declares, are decided before any
clause.
A clause comes before [what an associated type declares](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-before-declared-bounds/main.rs)
about itself, if they are apart in lifetimes alone. For `type Reader: Read<R>`
and `L: Library<&'a str>`, the clause `L::Reader: Read<&'b str>` decides what
`<L::Reader as Read<&'b str>>::Out` is.

The bounds that a trait declares of its own associated type may contain both
forms. Under
[`type Reader: Read<'a> + for<'x> Read<'x>`](../../validation/suite/rust-trait-solving/tests/spec/hosted-members-bound-twice/main.rs)
a use that both answer takes the bound written last, so a function can read a
local text here, and not if the two are written the other way around. A bound
that says what `Reader::Out` is comes first for a use of that type. Two bounds
for single lifetimes, like `Read<'a>` and `Read<'static>`, are an error again.

An [inferred collection](../../validation/suite/rust-trait-solving/tests/spec/projections/collection-inputs/empty.rs)
can have a bound `C: Store<Self::Item>`. If the source already supplies
a tuple containing a slice, a later insertion can coerce an array borrow
to that slice while the element type is still open. Check the lifetime
of [each inserted borrow](../../validation/suite/rust-trait-solving/tests/spec/projections/collection-inputs/short.rs).

A [constant array](../../validation/suite/rust-trait-solving/tests/spec/projections/collection-inputs/constant.rs)
of static references may supply a shorter borrow through an associated
equality. That equality cannot extend the lifetime of a
[local input](../../validation/suite/rust-trait-solving/tests/spec/projections/collection-inputs/escape.rs).

A method bound can contain a projection in a trait argument.
In the [drain example](../../validation/suite/rust-trait-solving/tests/spec/projections/method-inputs/drain.rs),
the implementation sets `Self::Item = T`. The bound
`C: Consumer<Self::Item>` therefore supplies `C: Consumer<T>` when
the method calls `bridge`. Use the same implementation to determine
`C::Result`. A consumer for a different input type cannot satisfy
the call, even if it has the same result type.

A call can [infer a type argument](../../validation/suite/rust-trait-solving/tests/spec/projections/linked-input/pair.rs)
from an operand and immediately use it in another bound. Once the operand
identifies `O` in `O: Split<I::Item>`, use the selected implementation to
interpret both `O::Left` and `O::Right`. Each result still needs the
required `Store` implementation.

When [a projected type in an impl header](../../validation/suite/rust-trait-solving/tests/spec/projections/header-results/associated.rs)
depends on another equality, use all the information from the match.
For example, `F: Transform<T, Output = U>` determines `U`. That lets
you interpret `C::Value` through `C: Sink<U::Element>`. Check the
selected implementation's bounds and its promised result equality.
A fixed replacement such as `u16` still needs evidence that it equals
the required `C::Value`. To save work, an equality may wait until the result or
[an input of the header](../../validation/suite/rust-trait-solving/tests/spec/hosted-inputs-that-equalities-decide/main.rs)
needs what it determines, as `K::Short` needs `K`.

An [implementation header](../../validation/suite/rust-trait-solving/tests/spec/projections/array-header-arguments/)
can name the associated type of its parameter. In
`impl<A: Array> Make<A::Item> for Rows<A>`, a known item can fix the
element of `Rows<[_; 1]>` when `[T; 1]` implements `Array<Item = T>`.
Check the resulting implementation and all its bounds. A different
array length still needs its own implementation.
Match such an argument last, wherever you look for an impl: for the
[value of an associated constant](../../validation/suite/rust-trait-solving/tests/spec/hosted-constants-below-projecting-headers/main.rs)
of `Bits<Mode, u16>` in `impl<F: Flag> Type for Bits<F, F::Raw>`, `Mode` gives
`F` first, and then `<Mode as Flag>::Raw` has to be `u16`.

When the first argument fixes `S` in a [call](../../validation/suite/rust-trait-solving/tests/spec/projections/borrow-arguments/)
to `fn accept<S: Values>(&S, &S::Item)`, use that choice to check the
second argument. A value of type `&&S::Item` can then coerce to
`&S::Item` whether the caller infers `S` or writes it explicitly. The
caller still needs evidence that an unrelated element type matches.

In a call taking `&C` and `C::Item`, allow a [shared borrow inside a wrapper](../../validation/suite/rust-trait-solving/tests/spec/projections/borrow-arguments/wrapped.rs)
to shorten covariantly in either argument order. A [mutable reference](../../validation/suite/rust-trait-solving/tests/spec/projections/borrow-arguments/wrapped-mut-reject.rs)
to `C` keeps its referent invariant. A result cannot
[outlive the source of the borrow](../../validation/suite/rust-trait-solving/tests/spec/projections/borrow-arguments/wrapped-escape-reject.rs).

When a [method](../../validation/suite/rust-trait-solving/tests/spec/projections/method-equalities/) requires
`F: Feed<Item = Self::Part>`, an implementation can repeat that equality.
If it defines `type Part = Self`, both spellings supply the same result
for `F::Item`. Use that result when comparing signatures. An implementation
that requires a different item type adds an invalid restriction.
The bound of an associated type can state such an equality too. With
`type Cursor: Cursor<Step = Self::Step>`, an adapter's signature may name
[either member](../../validation/suite/rust-trait-solving/tests/spec/hosted-bounds-relate-members/main.rs).
Read the trait's lifetime clauses with the impl's types too. Where the trait
requires `Self::Value: 'static` and the impl defines `type Value = T`, its
method may [write `T: 'static`](../../validation/suite/rust-trait-solving/tests/spec/hosted-method-outlives-clauses/main.rs).
If it defines `type Value = Vec<T>`, the promise says nothing of `T` alone.
Treat [`Copy` and `Clone`](../../validation/suite/rust-trait-solving/tests/spec/hosted-clone-clauses-on-members/main.rs)
like your own traits there: `T: Copy` is the trait's `Self::Elem: Copy` if
`type Elem = T`. A struct's clause `L::Word: Clone` proves what its fields need.

An associated constructor can name a projection with a freshly inferred
trait lifetime. Once that lifetime and the caller's lifetime must outlive
each other, both uses of the same projection share its outlives bounds.
The source borrow must still last as long as the value stores it
(`tests/spec/projections/constructor-lifetimes/`).

Definition-time bound classification also examines the associated equality's
result. A nested nonempty function-pointer lifetime binder defers satisfaction
of that equality until use, even if no lifetime escapes the callable. Such a
declaration grants no proof to callers; incompatible equalities still reject
when demanded. rust-traits owns the corresponding subject and trait-argument rule.

When two inherent impls define a method with the same name, compare
their [receiver types](../../validation/suite/rust-trait-solving/tests/spec/projections/overlap-projections/).
For example, a view holding `&T` cannot be the same type as a view
holding `&mut U`. An associated type in a default argument can
remain unknown when the rest of the header proves the two disjoint.
Reject duplicate methods if the headers can still overlap.

A method receiver may be an [aliased view](../../validation/suite/rust-trait-solving/tests/spec/projections/aliased-views/)
with a projected default argument. When an associated result identifies
the view, use its storage type to determine the element and select the
method. A change in dimension must preserve the original borrow.

An [input view](../../validation/suite/rust-trait-solving/tests/spec/projections/view-inputs/) can have a
default argument such as `<ViewRepr<&'a i64> as Storage>::Elem`. Resolve
the associated type under the input lifetime when forwarding the view
to a generic call. The element type can be concrete even while the
reference has a lifetime bound by the signature. When a method takes
the view [by value](../../validation/suite/rust-trait-solving/tests/spec/projections/view-inputs/by-value.rs),
use that element type for both the parameter's storage and the call,
even if the method has no type parameters.

An [associated type bound](../../validation/suite/rust-trait-solving/tests/spec/projections/member-inputs/)
can use another associated type as an input. With
`S::Pending: Replace<S::Elem, Output = S>` and `S::Elem = R`, a call
through `Replace<R>` must still return `S`. Without the output equality,
the call alone cannot justify returning `S`.

Resolve the [type before `::`](../../validation/suite/rust-trait-solving/tests/spec/projections/constructor-prefix/)
using the caller's associated type equalities. If the last argument of
`Row<S, D>` defaults to `S::Item` and the impl requires
`S: Store<Item = A>`, `Self::create` sees `Row<S, D, A>`.
The constructor still needs its own bounds on `S` and `D`.
The member has [that type's lifetimes](../../validation/suite/rust-trait-solving/tests/spec/hosted-members-of-associated-types/main.rs).
With `type Out = Split<'t>`, `Self::Out::Parts(name, value)` is a `Split<'t>`, whatever
other lifetimes `Self` names. In `<T as Open<'i>>::File::read`, `'i` belongs to the
trait that declares `File`, not to `read` or its trait.
Look up what the path names before you take a prefix for a type: in
[`numbers::Whole::is_whole(&n)`](../../validation/suite/rust-trait-solving/tests/spec/hosted-trait-paths-through-modules/main.rs)
it is the trait, and the argument decides `Self`.

The expected type of a [method call](../../validation/suite/rust-trait-solving/tests/spec/projections/method-outputs/)
can determine a trait argument. For example, suppose `View<A>` has a
single implementation of `Change<B>` and it defines `Output = View<B>`.
If the caller expects `View<u8>` from `change()`, infer `B = u8`.
The call still needs to satisfy the impl's bounds. When different
impls are possible, the associated output alone cannot choose one.

For [a call through the trait](../../validation/suite/rust-trait-solving/tests/spec/projections/method-outputs/semantics/),
`Source::read(&source)` infers `Self` from its argument. A caller bound
`S: Source` then supplies `S::Item` even inside a result such as
`Packet<Self::Item>`. Apply the same rule in semantic listings. A unique
bound can determine the trait's other inputs. Two applicable bounds
with different inputs still require a choice from the caller.

Before you check the operand of a borrow, let the pending goals say what it must
be. A set of `Key<Word>` has only [one way to borrow its keys](../../validation/suite/rust-trait-solving/tests/spec/hosted-keys-built-for-a-lookup/main.rs),
so in `set.contains(&Key::of(boxed))` the operand is a `Key<Word>`, and the
`&Box<Word>` inside it coerces to `&Word`. A `String` can be borrowed in two
ways and decides nothing.

For [a function taking only `S::Item`](../../validation/suite/rust-trait-solving/tests/spec/projections/member-inference/semantics/),
the item cannot determine `S`, even if only one type implements `Source`.
If `receive<S: Source>(item: S::Item)` returns `S`, discarding its result
still leaves `receive(1)` ambiguous. An explicit type argument, a separate
parameter such as `&S`, or an expected result of type `Sensor` can fix
`S`. Check the item against the associated type once `S` is known.

Use a [method’s bounds](../../validation/suite/rust-trait-solving/tests/spec/projections/method-premises/)
in its body after resolving projections. Suppose `Holder<T>` implements
`Storage` with `Item = T`. A method that requires `Self::Item: Duplicate`
can call `Duplicate` methods on the stored `T`. A bound on a different
associated type applies only to the type that member selects.
The clause also says what the shorthand `T::Real` means in that method. This
includes the paths that [a macro expands to](../../validation/suite/rust-trait-solving/tests/spec/hosted-method-clauses-in-macros/main.rs)
there. Their positions can lie outside the method's text, so find the method by
the syntax tree.

Keep the lifetime bounds implied by [borrowed types in impl headers](../../validation/suite/rust-trait-solving/tests/spec/projections/borrowed-header/)
when normalizing projections. Suppose the default argument for
`Row<S>` is `S::Item`. If `S: Storage<Item = A>`, an input
`&'a Row<S>` implies `A: 'a`. This holds for both the receiver type
and a trait argument. A different lifetime still needs its own proof.
A projection in a field requires this without a clause, also
[inside a function pointer](../../validation/suite/rust-trait-solving/tests/spec/hosted-bounds-from-function-fields/main.rs):
a field `&'a fn(R::Value)` requires `R::Value: 'a`.
The bound holds of [what the projection is](../../validation/suite/rust-trait-solving/tests/spec/hosted-implied-bounds-on-values/main.rs)
as well.

The trait's own clauses count too. With `trait AsArray<D: 'static>`, the result
`T::Sql` of a function under `T: AsArray<D>` [implies `D: 'static`](../../validation/suite/rust-trait-solving/tests/spec/hosted-signatures-imply-static-bounds/main.rs).
Look for such projections inside function pointers and objects as well. The
clause by itself implies nothing, and neither does a `T::Sql` that an equality
makes a `String`.
A signature implies what its types need, not what the implementation needs that
decides a projection in them. With a field `P::State` and `impl<D: 'static> Param
for Query<D>`, `fn f(set: Set<Query<&str>>)` is an error: nothing makes the
elided lifetime `'static`. rustc accepted this once, and a widely used crate came
to rely on it. rustc still implies the bound for
[the `ParamSet` of a crate named `bevy_ecs`](../../validation/suite/rust-trait-solving/tests/spec/hosted-implied-bounds-of-parameter-sets/main.rs),
by itself or behind references. Programs that use the crate need this exception.

What a trait bound says about lifetimes counts as an assumption too, also where
only the [signature of an impl's method](../../validation/suite/rust-trait-solving/tests/spec/hosted-lifetimes-implied-in-contracts/main.rs)
needs it. With `N: Label` and `trait Label: 'static`, an input may be
`<&'static Tagged<N> as Query>::State`.

An implementation can require `S::Item: 'static`. Where it is
[used](../../validation/suite/rust-trait-solving/tests/spec/hosted-projected-lifetime-conditions/main.rs),
normalize the projection and apply the requirement to the result: a stream
that borrows an array satisfies it if its items borrow nothing. If the items are
[references into the array](../../validation/suite/rust-trait-solving/tests/spec/hosted-projected-lifetime-reject/main.rs),
the use is an error. The normal form can be a projection of a
parameter. If `Counted<B>` defines `Data = B::Data`, a call that requires
`<Counted<B> as Body>::Data: 'static` is valid where `B::Data: 'static` is known.
A struct requires it by a clause or by a field such as `&'a mut Vec<I::Item>`.
Do the same for [every such type in a body](../../validation/suite/rust-trait-solving/tests/spec/hosted-struct-clauses-on-results/main.rs),
that of an expression, a pattern or the owner of a constant: for the bytes of a
text, `I::Item: 'a` is `u8: 'a` and not a requirement on the text.
An [associated type's declared bound](../../validation/suite/rust-trait-solving/tests/spec/hosted-definitions-outlive-by-projection/main.rs)
can hold by such an implementation too. For `type Service = Boxed<Vec<T>>` the
requirement is then `T: 'static`, and the impl around the definition has to
say so. It is checked after the proof: if you drop the types that a proof made,
keep those that its requirements name.

A default argument can be a projection in the impl's
[receiver type](../../validation/suite/rust-trait-solving/tests/spec/projections/default-receivers/). For
`struct Bucket<S, A = <S as Storage>::Item>`, the bound
`S: Storage<Item = A>` in an impl of `Bucket<S>` establishes that
`Self` is `Bucket<S, A>`. Apply the same equations to the receiver
and its target when checking the signature.

A trait's default can name the trait's lifetimes, as in
`trait Store<'page, 'text, T = &'text str>`. Where a path
[leaves that argument out](../../validation/suite/rust-trait-solving/tests/spec/hosted-defaults-with-the-traits-lifetimes/main.rs),
put the path's lifetimes into the default: `<Echo as Store<'a, 'static>>::Kept`
is a `&'static str`. If you lose them, safe code can return a reference to a
freed string. Under `for<'row> View<'row>` the default has
[the bound lifetime](../../validation/suite/rust-trait-solving/tests/spec/hosted-defaults-that-borrow-self/main.rs).

Parameter-default eligibility uses the original bound before projection
normalization. An erased lifetime still defers that bound, while a lifetime
introduced by the normalized result does not. Type/const default subjects are
indexed from normalized clauses separately. `tests/spec/default-requirements/`
checks both directions and keeps actual uses subject to the complete bound.

The order of impls has no meaning, so an associated type can
[name what a later impl defines](../../validation/suite/rust-trait-solving/tests/spec/hosted-definitions-name-later-impls/main.rs).
With `type Output = Vec<<Names as Table>::Key>;`, comparing the signature of
`index` needs the impl of `Table`, even if it is not checked yet. Prepare the
impls that a normal form still names, and normalize again until none is left.
An impl's header can name such a type as well. With
`type Block = Array<u8, <Hash as Sizes>::Size>`,
[`impl Make<Field> for Block`](../../validation/suite/rust-trait-solving/tests/spec/hosted-headers-with-later-definitions/main.rs)
is one for the array that `Hash` decides. Normalize the headers again once all
of them are read, before you select an impl.
A signature can also name the impl it stands in at
[other arguments](../../validation/suite/rust-trait-solving/tests/spec/hosted-signatures-that-wait-for-impls/main.rs), or a projection
that more than one impl may still match. Compare it with the trait's once all
impls are known.
Until then, an impl that does not fit is no reason for an error. In `type Item =
<<Self as Filter>::Parts as Parts>::Kept;`, [the impl of `Filter` for this type
may follow](../../validation/suite/rust-trait-solving/tests/spec/hosted-definitions-before-the-impl-they-need/main.rs),
and nothing can be said about its `Parts` before.
The [header of an impl](../../validation/suite/rust-trait-solving/tests/spec/hosted-headers-name-later-impls/main.rs)
may wait too: `impl Mul<<Small as Curve>::Point> for Number` is for `Offset`
only once the impl of `Curve` is read. If a signature needs the product,
prepare the impl of `Curve` first and the one of `Mul` after it.

If you normalize signatures while you still read impls, one candidate is not
enough to choose. `impl<T: Plain> Measure for T` matches `Volts` by its header,
but [an impl that comes later](../../validation/suite/rust-trait-solving/tests/spec/hosted-projections-before-their-impl/main.rs)
may be the one for `Volts`. While such an impl is left to read, prove the
candidate's bounds first. If you take it anyway, the
[method of an impl and its callers](../../validation/suite/rust-trait-solving/tests/spec/hosted-projections-that-blanket-impls-decide/main.rs)
can disagree about the type of the result.

Normalize projections through aliases, nominal fields, callable signatures,
method contracts and demanded bodies. Preserve declaration-time formation and
lifetime obligations even if the resulting type no longer mentions their inputs.
The normal form keeps [the lifetimes that the type binds](../../validation/suite/rust-trait-solving/tests/spec/hosted-aliased-associated-signatures/main.rs):
a local of type `Form<u32>` with `type Form = fn(&str) -> &str` takes a new
lifetime at each call. If you erase lifetimes for some questions, remember
those answers apart from the full ones.
Keep retained declaration field types available for variance while layout consumes
normalized storage. Associated equality is not injective: equal output types do
not establish equality of Self or any trait argument. An associated equality
whose subject still holds inference variables, such as `<E<?X> as It>::Item ==
u16` from a blanket implementation's condition, infers them through the member
of the only implementation header that can match that subject; ambiguous headers
and a differing member still reject. A subject whose trait input is itself a
projection, such as a flattened iterator's
`<<I as Iter>::Item as IntoIter>::Item` while its element is an open integer,
leaves the member to ordinary normalization. A selected implementation's member
that names a header variable only a projection premise determines, as `T` in
`impl<'a, T: 'a + Copy, I: Iter<Item = &'a T>> Iter for Copied<I>`, takes that
premise's own normal form, so `next` on a `Copied` chain over open integers
yields the slice's own integer before `+=` or an `Iter<Item = u8>` bound fixes
it. That normal form may itself still be open: through a blanket
`impl<I: Source> IntoSource for I`, `B` in `impl<B, P: Out<Value = B>> Source
for Wrap<P>` is the caller's open `T` of `P = (T,)`, which an
`IntoSource<Item = Big>` bound then fixes, and a bound the premise's own
type cannot meet rejects (`tests/spec/projections/member-inference/`).
A literal of open type selects an implementation in the same way, if
[only one can apply to an integer](../../validation/suite/rust-trait-solving/tests/spec/hosted-open-literal-projections/main.rs)
or a float. Its type may stay open in the member, as in `Vec<{integer}>`.
A function may fill [the open parts of a pointer type](../../validation/suite/rust-trait-solving/tests/spec/hosted-items-at-open-pointers/main.rs),
as in `label as fn(u8) -> _`. Give its signature fresh lifetimes first: a
parameter of `label` inside the `_` has no meaning in the body, and would keep a
projection of the pointer type from its implementation.

An equality can also give a projection the value that it is waiting for. Under
`T: Gives<F>, F: Join<Output = F>`, a call
[`one(from).join(one(from))`](../../validation/suite/rust-trait-solving/tests/spec/hosted-sums-of-their-own-type/main.rs)
asks for `T: Gives<?F>` and `?F: Join<Output = ?F>`. The projection settles only
once `?F` is known, so do not let the first goal wait for it. The one bound of
the caller that fits `T: Gives<?F>` decides `?F`.

In [nested pairs](../../validation/suite/rust-trait-solving/tests/spec/projections/nested-pairs/), the rule
`A: Sequence, B: Sequence<Item = A::Item>` uses the left input twice.
After proving the two trait bounds, reuse the left proof when checking
the equality in the same context. Both a borrowed item and a copied
value can pass through many pairs. Keep the lifetime requirements
of the copying implementation and reject a mismatched final item.

A [forwarded item](../../validation/suite/rust-trait-solving/tests/spec/projections/forwarded-items/) can also pass
through a receiver that an equality determines. For example, if
`I::Item: IntoValues<Iter = U>` fixes `U`, use that receiver to resolve
`U::Item` before defaulting a literal. A call requiring `Item = u16`
can then infer a nested integer's type. Reject an explicit `u32` there.
This works in either direction. When the first source forwards
`U::Item`, the second one can determine a type argument missing
from a fieldless enum variant in the first source.

Use the same rule when the caller supplies a tuple with an open element.
For example, `impl<O, A: Alignment, S> Invariants for (O, A, S)` may define
`type Align = A`. If a method requires `I: Invariants<Align = Aligned>`
and the receiver supplies `I = (u8, ?A, bool)`, that member fixes `?A` to
`Aligned`. Check the impl's bounds after inference. Two applicable impls
with the same member leave the choice ambiguous
(`tests/spec/projections/tuple-inference/`).

In [a method on a nested field](../../validation/suite/rust-trait-solving/tests/spec/projections/nested-receivers/),
`T: Table` can imply `T::Row: Row` and then
`<T::Row as Row>::Cell: Field`. Use this last bound to check the
method's projected input even if the caller did not spell out the
intermediate bounds. The field's `Item` remains abstract unless a
separate equality fixes it.

A function can forward an operand with a known associated result such as
`F: Call<&'a u8, Output = (&'a u8, E)>`. Instantiate the callee's lifetimes
before matching the tuple or nominal result with that member. This fixes
`E` even when the call returns only `E::Mapped`. Check the resulting bounds
on `E` as usual (`tests/spec/projections/structured-results/`).

A projection on a caller parameter whose parent no premise names, as
`<T as KeySizeUser>::KeySize` under `T: Wrap` with `trait Wrap: InnerUser` and
only `impl<T: InnerUser> KeySizeUser for T`, takes the one applicable impl's
member once that impl's conditions follow from the premises. A function body
normalizes its parameter and result types this way in its own environment, also
below a reference, field or aggregate. The member may itself be a projection,
even of the same trait, as crypto-common's
`type KeySize = <T::Inner as KeySizeUser>::KeySize`. A premise naming the
parent, written or inherited from a supertrait, precedes the impl and keeps
the projection rigid. A condition the premises cannot prove rejects
(`tests/spec/projections/blanket-normalization/`).

The same body normalization applies to a projection on a nominal type that
still names parameters, such as `<Wrapper<T> as BlockSizeUser>::BlockSize`
below a slice. A closed subject normalizes where the type is written, but this
one waits for the body, whose premises prove the impl's conditions. digest's
`CtOutWrapper` forwards `&[Block<Self>]` to its inner core's
`&[Block<T>]` this way. The impl may name the wrapper or apply to it as a
blanket impl. A different member, an unprovable condition, or a premise
naming the wrapper's parent, which keeps the projection rigid, rejects
(`tests/spec/projections/nominal-normalization/`).

An associated type's definition is such a place as well. Under `(A, B): Range`
[the definition](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-over-impls-in-definitions/main.rs)
`type Key = <(A, B) as Range>::Size` stays as written, and
`<(A, B) as Range>::Size: Copy` proves its declared bound. Through the impl of
`Range` it would become a type that none of the clauses names.

The premises that a bound gives by its supertraits are normalized as the
written ones are. With `trait Reader<F: Format>: Parse<F::Input>`, a bound
`T: Reader<Text>` supplies
[`T: Parse<String>`](../../validation/suite/rust-trait-solving/tests/spec/hosted-projected-supertrait-arguments/main.rs)
once an impl gives `<Text as Format>::Input = String`.
An argument that names parameters [is normalized as well](../../validation/suite/rust-trait-solving/tests/spec/hosted-bounds-on-chosen-types/main.rs)
if an impl decides one of its projections.
So `F: Fn(<T as Wrap>::Full) -> bool` is a bound on `Option<T>` under
`impl<T> Wrap for T { type Full = Option<T>; }`, unless
[a premise names `T: Wrap`](../../validation/suite/rust-trait-solving/tests/spec/hosted-callable-bounds-on-members/main.rs).
What an associated type declares is such a premise too. With `R: Record` and
`trait Record { type Up: Head; }`, no impl decides `<R::Up as Head>::Family`.
An equality that a clause states [comes before the declared one](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-before-declared-equalities/main.rs):
under `P::IntoIter: Iterator<Item = Token>` the items are `Token`, not `P::Item`,
and nothing says that these are equal.
Equalities that [a trait states](../../validation/suite/rust-trait-solving/tests/spec/hosted-bounds-decided-by-traits/main.rs)
about its supertrait or its members decide a bound's projections as well.
So `trait Config: Same<Self::Call, Is: Describe>`, where `Same<T>` states `Is =
T`, lets each user of `Config`
[assume `Self::Call: Describe`](../../validation/suite/rust-trait-solving/tests/spec/hosted-bounds-on-supertrait-results/main.rs).
Assume the trait's own application while you decide what its clauses say. In
[`trait Value: Means<Self::Plain, Is: Scale>`](../../validation/suite/rust-trait-solving/tests/spec/hosted-supertraits-state-implied-bounds/main.rs)
`Self::Plain` is a type of its own, not what `impl<T: RealField> Value for T`
defines.
With `trait Step: Next<To = Self::After>`, a bound `type Size: Next<To: Clone>`
[holds by both names](../../validation/suite/rust-trait-solving/tests/spec/hosted-bounds-on-results-with-two-names/main.rs)
of the result: `<S::Size as Step>::After` is `Clone` if `S::Size` is a `Step`.

A premise about a parameter can decide an open argument: if `T: From<u8>` is all
you know of `T`, then `T::from(x)` takes a `u8`. A clause [without
parameters](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-about-known-types/main.rs)
such as `u64: From<bool>` decides nothing. It holds anyway, and `u64::from(x)`
may use any implementation.

The supertraits also decide what a path leaves open. `Self::add(..)` in an impl of
`trait Batch<M>: Mutate<M>` doesn't name `M`. If the clauses there have
[one `Self: Mutate<M>`](../../validation/suite/rust-trait-solving/tests/spec/hosted-arguments-by-supertraits/main.rs),
it is that one.

The receiver can also be an array, tuple or reference. For example,
if `impl<T: Element> Element for [T; 2]` defines `Word = T::Word`, a
function taking `&[Cell<<[T; 2] as Element>::Word>]` can return that
slice as `&[Cell<T::Word>]`. Prove the implementation's conditions
and respect an explicit bound on the receiver itself
([`structural-normalization`](../../validation/suite/rust-trait-solving/tests/spec/projections/structural-normalization/)).

When [a function input](../../validation/suite/rust-trait-solving/tests/spec/projections/forwarded-inputs/)
projects a member of another associated type, follow forwarding
definitions through the selected implementations. For example,
`<&str as Encode>::Output` may forward to `<&[u8] as Encode>::Output`.
Check the lifetime of each shared input and the resulting argument
type at the call.

In [a forwarding implementation](../../validation/suite/rust-trait-solving/tests/spec/projections/shared-self/),
`Trait::method(self, &local)` may infer a shorter shared reference as
`Self` when both arguments must have the same type. An associated
output spelled with static arguments can normalize to an owned value.
Reject a return that would let the reference to `local` escape.
For [two shared inputs](../../validation/suite/rust-trait-solving/tests/spec/selection/shared-referents/compare.rs)
of type `&Self`, the caller can also supply two `&&u8` values whose
inner lifetimes differ. Infer a common borrow for the call. A returned
reference still needs both inputs to live for its declared lifetime.
An exclusive `&mut Self` keeps its referent invariant.

A [record literal](../../validation/suite/rust-trait-solving/tests/spec/projections/record-literals/) can name
its struct through a supertrait's `Self::Record` or a parameter's
`T::Record`. Normalize that path with the same bounds as a type
annotation. Check field values against the resulting type arguments
and lifetimes. If the associated type stays abstract, the field names
alone cannot determine the struct.
One more name selects [a variant of an enum](../../validation/suite/rust-trait-solving/tests/spec/hosted-variants-of-associated-types/main.rs):
`Self::Error::Empty` and `Self::Error::Long { .. }` are values and patterns. The
alias `type Same<T> = T` names a struct as well, the one that its argument is.

A pattern can name [a variant or a constant](../../validation/suite/rust-trait-solving/tests/spec/hosted-variants-of-projected-enums/main.rs)
of such a type, as `<Self::Table as Table>::Column::Name` does. Normalize what
stands before the last name, then look for the name in the resulting type. An
associated type that stays abstract has no variants.

Inside a generic trait implementation, `Self::Member` normally resolves to
the implementation's selected type. A trait method's bound can imply the
implementation's own trait, directly or through a supertrait, as
`Self: MappedGenericSequence<T, U>` does in generic-array 0.14's
`inverted_zip`. Compare the signature and clauses with the member still
abstract. An [explicit projection](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/projected-parameter.rs)
can match `Self::Member`. Writing the selected type in its place can make
the [signature incompatible](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/selected-parameter.rs)
(E0053) or a clause stronger than the trait promises (E0276).

Keep the same `Self::Item` inside a parameter, a bound on
`Packet<Self::Item>` and a [return type alias](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/aliased-result.rs).
If `Extract<P>` names `<P as Unpack>::Value`, expanding
`Extract<Packet<Self::Item>>` must give the same result as
[writing the projection directly](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/qualified-result.rs).

Check the [body](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/assumed-supertrait.rs)
under the bounds the implementation method declares. With the same
`Self` bound, it cannot treat a parameter of type `Self::Member` as the
selected type without proof of equality. If it
[omits the bound](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/omitted-parent.rs),
the signature still owes the trait's contract, but the body can select
the implementation's definition. If the bounds supply two applications
of the same trait with [different arguments](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/ambiguous-parent.rs),
the shorthand is ambiguous.

An impl for `&'a u8` is generic in `'a`. The same rule keeps
[`Self::Item`](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/reference-projected.rs)
abstract in its [method signature](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/reference-selected.rs)
and [body](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/reference-body.rs)
when the method assumes a subtrait of the implemented trait.

Support inherent associated type aliases on concrete closed owners when the
source enables `inherent_associated_types`. A type and function of the same
name in one impl conflict. Distinct owners can use the names independently.
Generic owners, generic or lifetime-bearing members, and extra owner or
member conditions are beyond this subset. See the Rust Reference on
[associated types](../../validation/suite/rust-course/reference/src/items/associated-items.md#associated-types).
rust-generic-bounds handles generic associated type families and higher-ranked bounds.

### Associated constants

Support required trait constants, default trait values, impl overrides and
inherent associated constants using the existing constant-expression language.
Resolve qualified and unambiguous shorthand uses through typed declaration and
selection facts. Default values and overrides retain distinct selected identities.
Check an initializer under the clauses of its impl or trait, as you check a
function's body. With `S: Scale<Unit = u8>`, a constant
[of type `S::Unit`](../../validation/suite/rust-trait-solving/tests/spec/hosted-constant-types-under-equalities/main.rs)
is a `u8`.
Do not implement constant lookup by rendering an associated path and reparsing it.
Associated constants share the member inventory with methods and never hide a
method from receiver lookup. Beside two impls of a trait with a constant,
`(map.0).conv().0` still selects the one impl of `Conv<T>` for the receiver and
settles `T` before the field read; with two such impls the type stays unknown
(`tests/spec/constants/member-lookup/`).

In a `const fn`, `S::Row::<U>::measure()` calls through the bound of `type
Row<U>: [const] Measure where U: [const] Measure`. The bound is `[const]` only
[where the conditions on `U` are](../../validation/suite/rust-trait-solving/tests/spec/hosted-const-conditions-of-families/main.rs).
With `U: Measure` alone the call is valid at run time and an error in a constant.

A [value path inside a trait impl](../../validation/suite/rust-trait-solving/tests/spec/constants/impl-value-paths/)
can name an inherent constant that has the same spelling as a trait
method. For example, `Self::answer` denotes the constant even in the
body of `fn answer()`. To name the method as a function item use
`<Self as Properties>::answer`.

An array `[T::VALUE; N]` [evaluates the constant for each element](../../validation/suite/rust-trait-solving/tests/spec/hosted-repeated-associated-constants/main.rs),
as `[NONE; N]` does for a free one, so `T` need not be `Copy`. Ask for `Copy` only
after the path is resolved. A block around it, as in `[{ T::VALUE }; N]`, is a
value that is copied.

A private inherent constant can be used from its defining module.
Outside that module, consider a [visible trait constant](../../validation/suite/rust-trait-solving/tests/spec/constants/member-lookup/private-fallback.rs)
of the same name. An [implementation for an unrelated type](../../validation/suite/rust-trait-solving/tests/spec/constants/member-lookup/private-unavailable.rs)
does not grant access.

For an associated constant declared as `Self`, use the written receiver
as the expression type. A [call or later assignment](../../validation/suite/rust-trait-solving/tests/spec/constants/inferred-self/by-use.rs)
can then fill in the argument of `<Cell<_> as Seed>::START`. Require a
unique applicable implementation once the argument is known. Reject an
[unresolved choice](../../validation/suite/rust-trait-solving/tests/spec/constants/inferred-self/ambiguous.rs)
and a [receiver with no implementation](../../validation/suite/rust-trait-solving/tests/spec/constants/inferred-self/missing.rs).

As in a free constant, an elided lifetime in an associated constant's type is
`'static` (`tests/spec/constants/constant/lowir/elided-static.rs`),
even when the trait or impl [declares lifetimes](../../validation/suite/rust-trait-solving/tests/spec/hosted-constant-elided-lifetimes/main.rs).
The type has to show that it left one out: `&str` and `Label<'_>` do.
A [bare `Label`](../../validation/suite/rust-trait-solving/tests/spec/hosted-constant-hidden-lifetime-reject/main.rs)
is an error here, although a free constant accepts it.
The type that an implementation gives a constant may be
[a subtype](../../validation/suite/rust-trait-solving/tests/spec/hosted-constant-type-lifetimes/main.rs) of the declared one.

A [static slice constant](../../validation/suite/rust-trait-solving/tests/spec/constants/projected-slices/) of
type `&'static [<Self::Input as Source>::Item]` needs a static item type.
A bound on `Item`, including one inherited through a supertrait, can
prove this. When each projection has just one input, a static
`Self::Input` or a static `Self` also suffices. Check the override's
element type against the selected input's item type.

When a generic implementation [forwards a slice](../../validation/suite/rust-trait-solving/tests/spec/constants/forwarded-slices/)
from `T::ITEMS`, use `T::Item: 'static` to check its initializer too.
The slice must still have the promised lifetime and element type.

As for rust-traits's inherent functions, a value path to an inherent constant leaves
its owner's omitted arguments open even where they have defaults, also in a
const argument such as `Encoder<{ Oid::MAX }>`. The one inherent impl with that
constant fixes them: for `struct Oid<const N: usize = 3>` and only
`impl Oid<4> { const MAX: usize = 4; }`, `Oid::MAX` is 4. Two applicable impls
are ambiguous. For a generic impl, the expected result can still supply
arguments. For instance, assigning `Fill::ARRAY` of type `[Slot<T>; N]` to
a field of type `[Slot<U>; K]` determines both `T` and `N`. An argument
absent from the result still needs another constraint. A type path, such
as `<Oid>::MAX` or an alias `type A = Oid;`, applies the defaults
(`tests/spec/constants/omitted-owner-arguments/`).

Try using an associated constant as an array length before calling any
function in its crate. Compare a type that inherits the default with an
implementation that overrides it. The selected value must already be
available when the array type is checked.

Validate declaration types and unused definitions; instantiate generic values in
the selected owner's complete argument environment. Share evaluation for repeated
demands of the same identity, diagnose dependency cycles and retain the existing
overflow and invalid-value rules. Preserve parameter bounds and lifetimes when a
selected value reaches an expression, initializer or supported type-level use.
General constant statements and const functions remain rust-constant-evaluation responsibilities.

Use selected values in constant patterns and range endpoints. Constrain their
types during body inference, then evaluate and check structural equality and
coverage after initializer typing. Values must be available before function
specialization: unused owner parameters are permitted, but parameter-dependent
initializers and opaque caller assumptions cannot supply a pattern value. Keep
the requesting body's complete bound and lifetime proof when reusing a value.

### Selection, inference and normalization

Use typed goals, explicit parameter environments and isolated candidate equations.
Caller parameters are rigid; inference variables may settle from ordinary call
arguments or result context. An unresolved candidate can remain possible during
lookup, but cannot authorize the completed body. Retrying after inference must
use the completed goal without retaining assignments from failed probes.

Check every compatible assumption. A blocked opaque equation must not hide an
independent complete match; two complete matches remain ambiguous. A header that
gives [one unknown argument](../../validation/suite/rust-trait-solving/tests/spec/hosted-one-type-for-two-arguments/main.rs)
two types, as `Joined<u8, char>` does for `u16: Joined<T, T>`, is no match. Unresolved
inputs cannot be chosen by ignoring an alternative. Method-name ambiguity remains
a lookup error: later call arguments or expected return types cannot choose between
different applicable methods. Selected lifetime equations remain obligations of
the caller's ordinary region proof.

Compare candidates by [the normal forms](../../validation/suite/rust-trait-solving/tests/spec/hosted-projections-tell-candidates-apart/main.rs)
of associated types. `Field::<<Small as Curve>::Base>::parse` belongs to the
inherent implementation for what `Base` is. If a blanket implementation needs
`S::Response: Service<R>`, and no bound says so, its trait is no candidate, even
while `R` is open. One projection in its conditions can wait for a later one, so
go over them again as long as that settles any.

When a generic receiver has nested wrappers, use the known wrapper types
to rule out incompatible implementations. A recursive implementation must
still prove its innermost bound, as in the
[recursive method calls](../../validation/suite/rust-trait-solving/tests/spec/selection/recursive-walk/lowir/).

Lookup also normalizes the result of an inherent method. If that names `T::Part`
and the receiver's `T` has none, [pass over the method](../../validation/suite/rust-trait-solving/tests/spec/hosted-methods-without-a-result-type/main.rs)
and try the next candidate, a trait's method or one behind a dereference. If the
result names no such type, a clause `T: Parts` of the method that fails is an
error of the chosen method.

A trait method comparing two tuples can use a common, shorter lifetime
for independent reference fields. Preserve any unsolved integer types in
the other fields. If the method returns a tuple, a reference in its result
must still satisfy the caller's lifetime requirements
([tuple receivers](../../validation/suite/rust-trait-solving/tests/spec/selection/tuple-receiver/)).

When a call takes `&mut C` and `C::Input`, the selected impl can give
`Input` a lifetime from `C`. A shared reference passed for that input can
borrow for the shorter lifetime. If the impl requires `'static`, the
argument must meet that requirement
([projected inputs](../../validation/suite/rust-trait-solving/tests/spec/selection/projected-input/)).

An environment's premises hold at their normal form under its own associated
equalities. With `I: Iter<Item = A>`, the premise `I::Item: Dup` proves `A: Dup`
for calls, methods, nominal bounds and an associated type's declared bounds.
Under `R: Source<Item = u32>`, a member bound `View<Cell<Self::Item>>` on
`R::Results` and a premise `R::Results: View<Cell<u32>>` are one view, not two.
Associated type shorthand such as `A::Out` still names only bounds written on
the parameter (`tests/spec/projections/normalized-premises/`). The clauses
themselves are normalized under the premises
[as they are written](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-as-written/main.rs):
`where <I::Item as Iter>::Item: Dup` needs a premise `A: Iter` here, as
`I::Item: Iter` is not one. A lifetime clause such as `I::Item: 'static` comes
after the others and [gives `A: 'static`](../../validation/suite/rust-trait-solving/tests/spec/hosted-lifetime-clauses-on-results/main.rs).
In the header of an implementation it does so for
[the associated types defined there](../../validation/suite/rust-trait-solving/tests/spec/hosted-lifetime-clauses-in-headers/main.rs) too.
A clause may
also bound a parameter [under another name](../../validation/suite/rust-trait-solving/tests/spec/hosted-clause-by-another-name/main.rs),
an alias or `Self::Item`. A bound's
supertrait may declare the name, wherever the
[traits stand in the source](../../validation/suite/rust-trait-solving/tests/spec/hosted-supertrait-item-before-declaration/main.rs).
The clauses of an item [prove each other](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-prove-clauses/main.rs) too:
`J: Hire<Copier>` asks whether `Copier: Worker<J>` holds, and a `J: Clone`
beside it answers that, wherever `J` is declared.

An equality decides one application. With `T: IntoPage` and
`<T::Page as Page>::Last: IntoPage<Page = End>`, `T::Page` stays a
[type of its own](../../validation/suite/rust-trait-solving/tests/spec/hosted-rigid-result-premises/main.rs):
a premise about it does not hold for a struct that contains it.
Nor does the clause `I: Iterator` of a parameter hold for
[`Rows<I, I::Item>`](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-of-other-types/main.rs),
although its arguments have an associated type still to be normalized. If it
seems to, the impl for all iterators competes with the one for `Rows`.

A header may name an associated type of its own parameter, as
`Clone for Grid<S, S::Elem>` does. The other arguments decide that type. It needs
[no bound that the implementation does not write](../../validation/suite/rust-trait-solving/tests/spec/hosted-projected-clone-header/main.rs).

A lifetime that only an impl's clauses name is free: any that satisfies them will
do. For `impl<'s, I: Input<'s>, F: Convert<I::Span>> Sealed for Mapped<I, F>` it
can stand [inside a projection](../../validation/suite/rust-trait-solving/tests/spec/hosted-supertraits-by-free-lifetimes/main.rs)
alone. Match `<I as Input<'_>>::Span` with what the goal's environment has up to
this lifetime, and relate the two afterwards. Otherwise
`Stream<'s> for Mapped<I, F>` with the same clauses has no supertrait `Sealed`.

Qualified local projections may contain inference holes in Self and the trait's
type or const arguments. A unique header can refine those inputs while its own
premises remain pending, and its associated result shape can supply later type
constraints. Keep the selected parent proof and original application alive until
every condition completes. Defaults, including defaults involving Self, use those
same inference variables. Nested callable scopes preserve independent lifetime
slots through this process. See `tests/spec/selection/inferred-parents/lowir/`.

An instance of a generic body selects its members again for its concrete types.
When several headers match, every condition counts there too, asked about the
normal form of its subject: `S::Good: Priced` with `Good = Door` rules the impl
out ([conditions on an item](../../validation/suite/rust-trait-solving/tests/spec/hosted-item-conditions-select/main.rs)).
A call [inside the generic function](../../validation/suite/rust-trait-solving/tests/spec/hosted-implementations-for-open-types/main.rs)
needs this too, before its types are known. Normalize the condition's subject
under the function's clauses, and give an open parameter of the impl, such as
the `D` of `C: Connection<Database = D>`, the type that the equality says. A
clause of the function that makes both impls possible leaves the call ambiguous.

Normalize complete subject and argument graphs with bounded worklists. Retain
the selected impl, member, substitutions and proof obligations for later phases.
Keep immutable environments fixed for each query. A compatible candidate
must satisfy its input equations under the current assumptions. Reject a
candidate that would have to equate a rigid associated type with an
unjustified parameter or concrete type. A projection left in two complete
normal forms is a rigid alias: relate it to an application of the same
associated item through its inputs, whose lifetimes become region obligations.
An impl header whose trait argument projects through an impl lifetime, as in
`impl<'de, A: Seq<'de>> Convert<'de, A::Error> for D<A>`, therefore applies to
`<D<A> as Convert<'de, A::Error>>` and satisfies its own result bounds (see
`tests/spec/projected-lifetime-headers/`). Applications of one associated item
to identical inputs are one type before those inputs are known. Two pending
projections of `Res<?V, ?E>` are therefore equal without inferring either
variable; applications to different inputs stay distinct. A copy of a
projection under new regions, such as a projected receiver mapped into a
method's lifetimes, is a new application and needs its own normal form even
when no other projection is pending (`tests/spec/pending-projections/`).
A caller premise can supply the
projection that fixes an inferred trait argument. Preserve that projection
when checking the argument's type and coercion. The premise outranks a
blanket implementation that also matches while the argument is open:
under `Serde<A>: TryConvert<&'a Attribute, Error = Problem>`,
`Serde::<A>::try_convert(attribute)` normalizes its error to `Problem` beside
`impl<T, U: IntoValue<T>> TryConvert<U> for T`, and the operand must meet the
premise's argument (`tests/spec/selection/premise-precedence/`). Do not
publish an unfinished declaration environment to break a dependency cycle.
Structural type caches must not become caches of permission learned from a
particular caller.

Projection selection during header elaboration must wait for the exact compatible
impl header and then the selected associated definition. Resume the retained
query, including opened lifetimes and input proofs, rather than restarting the
normalizer. Interleaved body allocations remain outside its proof. Generic and
lifetime-bearing results must retain unused declaration debts after normalization.

When checking an impl method, normalize projections that use a lifetime
bound by the method itself. For example, an impl of
`Offset<<Cursor<'a, T> as Stream>::Checkpoint>` can accept
`&<Cursor<'_, T> as Stream>::Checkpoint` in its method. The local lifetime
may be more general than `'a`. Use the impl's trait premises in the new
scope while keeping its lifetime slots distinct from the method's. Reject a
fixed `'static` input or a projection that needs a stronger premise
(`tests/spec/projections/signature-binders/`).

Check the lifetime relationships of a method's [normalized result](../../validation/suite/rust-trait-solving/tests/spec/contracts/member-requirements/lowir/normalized-method-result.rs).
If `impl<Q> Key<Q> for u8` defines `Item = u8`, the result
`<u8 as Key<&'a &'b u8>>::Item` imposes no `'b: 'a` requirement.
Selection must still prove the impl's declared bounds.

A method on `&Row` may use `Self::Slice` from another impl for `&Row`.
Use the selected member when checking the method's parameters and passing
them to generic functions. The [constructor examples](../../validation/suite/rust-trait-solving/tests/spec/selection/reference-members/lowir/)
cover both named and elided receiver lifetimes.

A [field equality](../../validation/suite/rust-trait-solving/tests/spec/projections/open-field/equality.rs)
such as `A: Source<Value = B>` can fix the other field's type after
a use determines `A`. Normalize the associated type for that subject
before reporting an unconstrained `B`.

An equality decides [a lifetime](../../validation/suite/rust-trait-solving/tests/spec/hosted-lifetimes-from-equalities/main.rs)
as it decides a type. Under `impl<'a, T: Stream<Item = &'a str>>`, an associated
type may name `'a`, and at a use `'a` is the lifetime of that stream's items.
Accept a struct's parameter that only such a bound names. An outlives bound or a
trait's lifetime argument decides nothing.

With `specialization`, an unstable feature, an implementation inherits the
associated types it leaves out from the one that it specializes. Match the
inherited type's owner against the goal. If a parameter there
[follows from an equality only](../../validation/suite/rust-trait-solving/tests/spec/hosted-inherited-types/main.rs),
as `T` from `I: Iterator<Item = &'a T>`, and is not known yet, neither is the
type. Leave the projection as it is, and let the assumptions decide.

### Coherence and recursive obligations

Validate all impls, including unused ones, for orphan legality and overlap within
the supported crate and builtin-trait profile. Keep local trait/type identity and
covered parameter rules explicit. Compare full type and const argument equations;
lifetimes or a different associated value do not make overlapping impls disjoint.

The lifetimes that a function pointer's or an object's own binder declares are
an exception. `for<'a> fn(&'a str) -> &'a str` and
`for<'a> fn(&'a str) -> &'static str` are two types, and
[each may have an implementation](../../validation/suite/rust-trait-solving/tests/spec/hosted-impls-by-bound-lifetimes/main.rs).
So may `fn(T)` and `for<'a> fn(&'a T)`, since no `T` can name the binder's `'a`.
Such headers get the warning
[`coherence_leak_check`](../../validation/suite/rust-trait-solving/tests/spec/hosted-impls-by-bound-lifetimes/denied.rs).
Compare the headers with each binder's lifetimes opened as placeholders of
their own, and reject two that differ only in
[the binder's names or their order](../../validation/suite/rust-trait-solving/tests/spec/hosted-impls-by-bound-lifetimes/same.rs).
An implementation is chosen again when a generic function is compiled for
concrete types. That choice must see the same difference, although lifetimes are
erased by then.

A header can project one of its own parameters. `impl<T> Reach<T> for T` and
[`impl<T: Step> Reach<T> for Next<T::Unit>`](../../validation/suite/rust-trait-solving/tests/spec/hosted-headers-that-project-themselves/main.rs)
ask for a `T` that is `Next<T::Unit>`. That is no endless type, as a projection
can be anything. Put an unknown in its place, `T = Next<U>`, and relate `U` to
`<Next<U> as Step>::Unit` afterwards. If only one impl can apply, take its
header and definition: with `impl Step for Next<u8>` and `Unit = u16` there is
no such `T`. With `Unit = u8`, or if several impls may apply, the headers
overlap. So they do if this never ends. An impl for every `Next<T>` with
[`Unit = Vec<T>`](../../validation/suite/rust-trait-solving/tests/spec/hosted-headers-that-meet-in-a-projection/main.rs)
leaves no such `T` either, as no type is the `Vec` of itself.

A clause that cannot hold keeps two impls apart. `Paper: Render<T>` may hold for a
`T` of another crate even if this crate has no such impl. But if `Render` has a
[supertrait that `Paper` does not implement](../../validation/suite/rust-trait-solving/tests/spec/hosted-supertraits-keep-impls-apart/main.rs)
and only this crate could, no one can write the impl. When a goal is open to other
crates, ask for the supertraits of its trait before you count it as possible.
`Sized` counts among them: with `trait Never: Sized`,
[`[T]: Never`](../../validation/suite/rust-trait-solving/tests/spec/hosted-unsized-types-keep-impls-apart/main.rs)
can never hold. A type uses such a clause to say that it is not `Unpin`.

What can't hold may lie [some impls further down](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-refuted-below-others/main.rs).
`impl TryFrom<Json> for Document` can stand beside the library's `impl<T, U:
Into<T>> TryFrom<U> for T` if `Json: Into<Document>` is impossible. With
`impl<T: Into<Feature>> From<T> for Document` that depends on `Json:
Into<Feature>`, and so on. Follow the clauses of every impl that matches, and
limit how many you look at. A clause is impossible too if it makes a parameter a
part of itself: `Vec<T>: Inner<Of = Vec<T>>`, where `Of` of a `Vec<T>` is `T`.
The clauses of both impls have to hold together. With
`impl<P: Points> Describe for P` and `impl<S: Stretch> Describe for &[S]`, each
clause may hold alone. But if [the only impl of `Points` for a slice](../../validation/suite/rust-trait-solving/tests/spec/hosted-only-impls-keep-impls-apart/main.rs)
is the one for `&[Point<N>]`, then `S` is a `Point<N>`, which is no `Stretch`.
When a single impl can meet a clause, apply what it fixes to the other clauses,
and repeat this as long as something new is fixed.

That no impl exists refutes a clause only where someone would have to write one.
The language decides [who implements `Sized`](../../validation/suite/rust-trait-solving/tests/spec/hosted-overlaps-the-language-decides/main.rs):
`str` and structs that end in a slice do not, but every other struct does.
An associated type counts only if no other crate may add the impl that defines it.
`IntoIter<u32>: Iterator<Item = u8>` keeps no impls apart, since neither the
trait nor the type is of this crate.

Auto traits have a stricter rule. A crate implements another crate's `Send`,
`Sync` or `Unpin` for
[its own structs, enums and unions](../../validation/suite/rust-trait-solving/tests/spec/hosted-auto-trait-subjects/main.rs),
and not for a reference, a tuple or a
[`Box` of one](../../validation/suite/rust-trait-solving/tests/spec/hosted-auto-trait-box-reject/main.rs).
No implementation covers a trait object, whichever crate declares the auto trait:
an object has exactly the auto traits its type names. Otherwise safe code could
[pin a value that can still move](../../validation/suite/rust-trait-solving/tests/spec/hosted-auto-trait-object-reject/main.rs).

A type without an implementation of its own has an auto trait when its parts do.
A closure's parts are [the values it captures](../../validation/suite/rust-trait-solving/tests/spec/hosted-auto-traits-of-captures/main.rs).
Its result is no part of it, but it can be the type of
[a field elsewhere](../../validation/suite/rust-trait-solving/tests/spec/hosted-auto-traits-of-closure-results/main.rs):
`Peekable<Map<I, F>>` keeps a value that `F` returned. While the function around
the closure is still being typed, neither its captures nor its result may be
known. Let the proof hold for now, and prove it again when they are.
The pointer inside a `Vec` or a `NonNull` has a pattern type, which no
implementation names: it has the auto traits of the pointer that it restricts.
Every proof that walks through a type's parts needs this rule.
It should look at [each type once](../../validation/suite/rust-trait-solving/tests/spec/hosted-auto-traits-of-many-types/main.rs).
A part that an unfinished proof above has met holds as long as that proof's goal
does. Without this, the depth of the search for a syntax tree is the number of
its mutually recursive types. Keep the finished proofs, also under a clause such
as `Vec<u8>: Clone`, for later goals under the same clauses. Otherwise a chain of
types that each hold the next one twice doubles the work at every level.

When two headers meet, an auto trait condition keeps them apart only if
[a part of the type](../../validation/suite/rust-trait-solving/tests/spec/hosted-auto-traits-refute-by-parts/main.rs) can never have the
trait. With `impl<T: Send> Describe for T`, a struct that holds a type of your crate with
`impl !Send`, or an object that does not name `Send`, may have an impl of its
own. One that holds a `*const u8` may not: only the library's crate decides
whether pointers are `Send`, and a later version could change it. Most structs
have no part that refutes the trait, so their impls overlap.

Coherence asks whether headers can coexist, separately from whether a particular
caller proves their predicates. Missing implementations in the current registry
are not general negative evidence about other compatible implementations. Preserve
the existing special rules for builtin traits, derives and Drop conformance.

An impl's condition can rule out a type that
[only looks like a match](../../validation/suite/rust-trait-solving/tests/spec/hosted-impls-for-borrowed-wrappers/main.rs). The library's
`impl<I: Iterator> IntoIterator for I` says nothing of `&mut Wrapper<T>` as long
as `Wrapper<T>` is no iterator, and no other crate can make it one.

Relate both headers before resolving a [projected argument](../../validation/suite/rust-trait-solving/tests/spec/coherence/projected-arguments/closed.rs)
such as `Emit<T::Part> for Bag<T>`. A second header for `Bag<Row>` fixes
`T` to `Row`. If `Row::Part` is `u8`, an implementation for `u16` can
coexist. An [open input](../../validation/suite/rust-trait-solving/tests/spec/coherence/projected-arguments/open.rs)
can still produce a conflict.

A condition can rule out a shared input when its projection has a known
value. If `<u8 as Erase>::Repr` is `u8`, then
`impl<T: Erase<Repr = Handle>> Write for T` can coexist with
`impl Write for u8`. A matching member causes a conflict. An implementation
for `Months<T>` can give a member [the same value for every `T`](../../validation/suite/rust-trait-solving/tests/spec/hosted-conditions-on-generic-types/main.rs).
That value is known too. If several headers match the subject, only
[impls that can apply](../../validation/suite/rust-trait-solving/tests/spec/hosted-overlaps-by-impls-that-apply/main.rs)
count: one for every `T: Small` gives no value for a struct that is not `Small`.
When both
subjects remain open, two different required values alone cannot establish
disjointness (`tests/spec/coherence/member-conditions/`).

The same condition chooses between implementations
[inside a generic function](../../validation/suite/rust-trait-solving/tests/spec/hosted-conditions-on-a-body-parameter/main.rs).
There `T` is one fixed type of its own. If `<Tray<T> as Erase>::Repr` is
`Option<T>`, it is not `Handle`, and `Tray<T>` can only mean its own
implementation. Between two headers `T` stands for every type, so a `Repr = T`
makes them overlap. The header's arguments may
[name projections](../../validation/suite/rust-trait-solving/tests/spec/hosted-conditions-on-projected-arguments/main.rs)
as well. Compare their normal forms.
The value may also [name the header's parameters](../../validation/suite/rust-trait-solving/tests/spec/hosted-headers-apart-by-associated-types/main.rs).
With `type Plain = Items<T>` for every `List<T>`, a clause `T::Plain: Show`
rules all lists out if nothing implements `Show` for an `Items<_>`. An
implementation for some `Items<_>` is enough for an overlap, and so is a `Plain`
that is the parameter itself.

To find that value you may have to rule out another impl
[by such a condition](../../validation/suite/rust-trait-solving/tests/spec/hosted-equalities-ask-equalities/main.rs)
first. `impl<T: Feed<Source = T>> Feed for &mut T` matches `&mut &mut Shelf<T>`
only if `&mut Shelf<T>` is its own source, and the same impl answers that only
if `Shelf<T>` is. Follow a few levels of this, and count a condition below them
as possible.

Consider [two blanket implementations](../../validation/suite/rust-traits/tests/spec/impl-selection/recursive-literal.rs)
that require one another. Replacing the argument with an unsuffixed
integer can introduce fresh inference variables on each turn. The
obligation still needs a finite answer even if the variables make every
query look different. Check the fully typed input and a concrete proof
as controls. Preserve rust-trait-objects's separate rules for auto traits.

An equality such as `T: Deref<Target = C>` decides `C` only if `T: Deref` holds.
Check that before [an earlier condition on `C`](../../validation/suite/rust-trait-solving/tests/spec/hosted-conditions-ask-again/main.rs),
which could ask for the same implementation again.
The same goes for an implementation that matches beside others: leave it out if
one of its clauses cannot hold, before you follow [its equalities](../../validation/suite/rust-trait-solving/tests/spec/hosted-equalities-of-other-impls/main.rs).
With `R: Record, Row<R::Key>: Target<Filter = F>`, a `Row<u8>` that is no
`Record` asks about a `Row<_>` again, without an end.

Two implementations can [require each other](../../validation/suite/rust-trait-solving/tests/spec/hosted-mutual-impls-reject/main.rs).
With an undecided argument, each turn of that cycle asks about a new variable.
Compare such questions up to the names of their variables, and stop at the
first one that is its own ancestor. The answer is an ambiguity, not a proof.

`#[rustc_must_implement_one_of(read_buf, read)]` on `std::io::Read` lists two
provided methods that call each other. Reject an implementation that
[writes neither](../../validation/suite/rust-trait-solving/tests/spec/hosted-alternative-methods/main.rs).
Record the listed methods in the crate's metadata.

Traverse recursive obligations iteratively, with explicit pending, active and
completed states and bounded work. An inductive cycle is not a proof. A cycle
cutoff is also not a reusable negative answer for its ancestors. Cache only
completed results under the full environment, query mode and binder scope.
Reused evidence with fresh lifetime identities must be rebased before use.
Repeated subgoals should share work without sharing permissions across callers.

An undecided answer is worth keeping too, for the rest of one search. While the
kind of a row [is not known](../../validation/suite/rust-trait-solving/tests/spec/hosted-undecided-rows/main.rs),
every column tries the implementations for rows of all sizes, and each of them
asks the same about columns that are just as unknown. Compare these questions up
to the names of their variables as well. Keep only an answer that rests on
nothing but the question: another goal or a projection may still decide one of
its variables.

A limit on the depth of the search is not enough. With `impl<T> Measured for
Deep<Deep<T>> where Deep<T>: Measured, Deep<T>: Measured`, a goal
[`Deep<_>: Measured`](../../validation/suite/rust-trait-solving/tests/spec/hosted-conditions-that-spread/main.rs)
has two conditions like itself, each of those has two more, and 128 levels are
never reached. Count the conditions below one use as well, and report an error
past a limit that no real program comes near.

Programs that compute with types stay below such a limit only if each step is
decided. In `Rest: Emit<Left::Bit, Left::Left>`, an associated type
[chooses the implementation](../../validation/suite/rust-trait-solving/tests/spec/hosted-choices-by-projected-arguments/main.rs).
Normalize the arguments of a condition before you try the candidates. An
argument that is still unknown matches all of them. If two of them lead to the
next condition of this kind, `n` steps try `2^n` combinations.

The depth limit is the crate's `recursion_limit`, 128 unless it says otherwise.
[The same number](../../validation/suite/rust-trait-solving/tests/spec/hosted-levels-of-a-recursion-limit/main.rs)
bounds normalization and the dereferences that one method call, field, index or
coercion makes by itself. A crate can lower it too: with a limit of 8, a ninth
such dereference is an error although the type has it. Normalization counts how
deep a projection stands within the results that led to it. One type may take
[many more steps](../../validation/suite/rust-trait-solving/tests/spec/hosted-many-steps-of-few-levels/main.rs)
than that, side by side.
Count the levels of a proof from the obligation itself. rustc's default solver
accepts a deeper one if an earlier line happens to have proved its last part.
Don't copy that: whether a line compiles would depend on the lines before it.

Record formation requirements on the written type before normalization.
A projection can reduce to `u8` while an inner reference still has to outlive
an outer borrow. Test both a static input and a short local borrow at the
call site. Compare [incompatible inherited equalities](../../validation/suite/rust-trait-solving/tests/spec/contracts/equations/lowir/unused-conflict.rs)
with a diamond that repeats the same result. An inherited requirement can
need a proof even without a call. Keep the assumptions and substitutions
that justify a normalization with any result you reuse.

### Where an associated bound applies

What a trait declares of a generic associated type
[holds for each of its uses](../../validation/suite/rust-trait-solving/tests/spec/hosted-bounds-of-family-members/main.rs), whatever the
lifetime. Ask these bounds before the impls for every type: with `type Key<'a>:
Into<u8>`, `key.into()` is a `u8`, although `impl<T> From<T> for T` matches too.
A nested bound such as `Iterator<Item: Copy>` counts as well. Two declared
bounds on one trait leave its argument open.

Check these bounds at each implementation
[with the lifetimes that they name](../../validation/suite/rust-trait-solving/tests/spec/hosted-lifetimes-of-declared-bounds/main.rs).
`type Kept<'a>: Get<'static>` rejects `type Kept<'a> = &'a str`, although
`&'a str` implements `Get<'a>`. The same holds for the `impl Get<'static>` that
a trait's method returns. A proof that ignores lifetimes is not enough: a
generic caller could keep a reference to a freed value.

A closure or future that holds a `T::View<'_>` is `Send` because the trait
declares `type View<'a>: Send`
([test](../../validation/suite/rust-trait-solving/tests/spec/hosted-declared-bounds-of-held-values/main.rs)).
A held type has unknown lifetimes, so prove the goal with a placeholder for each
one. Put the placeholders into the declaration's bounds, those of its
supertraits included. Do not match the held type with what the function assumes
for its own `'t`: a `where T::Out: Send` that the caller writes says nothing of
other lifetimes. The binder of `for<'z> Pair<'a, 'z>` needs numbers that no
placeholder has. Otherwise a bound for one `'a` answers for all.

A method's extra clause is local to that method. Check
[its sibling](../../validation/suite/rust-trait-solving/tests/spec/associated-types/sibling-copy-reject.rs) in the
sibling's own environment. A bound on an associated type
is a promise to every user of that projection.
A call proves the clause for its own lifetimes. `where Self::Span: 'b` can come
down to `<P as Parser<'a>>::Span: 'b`, and a
[lifetime within the projection](../../validation/suite/rust-trait-solving/tests/spec/hosted-method-clauses-on-projections-with-lifetimes/main.rs)
is then one of the calling function's.
The clause may be about [`Self`](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-of-a-members-self/main.rs):
with `where Self: Clone`, a trait's method can return a `Cow<'_, Self>`, and its
default body can make one. Every member also assumes the trait itself of `Self`.
In `trait Read<'a>`, a method's `where Self: Read<'static>` therefore meets a
second clause that differs in its lifetime alone, and is an error.

A clause without parameters, `where (): Named`, must hold where it is written,
on an associated type as on a function. So must
[what it says of an associated type](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-on-known-types/main.rs):
`where Range<u8>: Iterator<Item = u16>` is an error.
Decide this before you normalize. In `impl<T> Marked for Vec<T>`, whose `Mark` is
`()`, a method's `where Self::Mark: Named` is
[a clause of `T`](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-of-generic-impls/main.rs),
which each use of the method has to prove. The same clause in an implementation
for `u8` names no parameter and is an error.
The same holds of what a clause with a parameter implies: if `FormatTo<T, W>` has
the supertrait `Format<T>`, `where Long: FormatTo<u8, W>` needs `Long: Format<u8>`
where it is written.

A clause such as `for<'a> &'a Shelf: Source` names no type parameter, but it
[names a lifetime](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-on-borrowed-known-types/main.rs)
and decides like one that does: `<&'s Shelf as Source>::Item` stays as it is,
though an implementation says what it is. Normalize the function's other
clauses under it too. Otherwise the input of `F: FnMut(<&'s Shelf as
Source>::Item)` is another type than that of the value given to `F`.
`'static` is [no such lifetime](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-over-static/main.rs).
`where Short: Format<Name<'static>>` says nothing that the implementations do not
say, and hides none of them: a call for `Name<'a>` and the value of an associated
type come from the implementation.
If [lifetimes are the function's only parameters](../../validation/suite/rust-trait-solving/tests/spec/hosted-clauses-on-borrowed-fields/main.rs),
no instance of it gives the type parameters a value. So replace such a type by what
the implementation says after the borrow check, before you lay out the body's
types.

In [the projected implementation](../../validation/suite/rust-trait-solving/tests/spec/assoc-bounds/projected-supertrait-valid.rs),
the trait argument determines the owner of the projection. Check that
the selected field satisfies the declared supertraits when validating
the owner's definition. Assuming the promise at that point would let
[the missing Copy bound](../../validation/suite/rust-trait-solving/tests/spec/assoc-bounds/projected-supertrait-reject.rs)
prove itself.

## Command-line interface

```text
rustgm --emit-trait-semantics [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
rustgm --emit-lowir [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
```

Use rust-procedural-lowering's input and output options. Keep rust-traits's `--emit-semantics` format.
Trait inspection reports the associated declarations, result contracts,
selected definitions, and normalized uses. LowIR lowering also requires
the complete lifetime and ownership proofs.

## Output format

Start the inspection with `trait-semantics 1`, followed by rust-traits's typed
records. Write the additional rows before the `eof` summary.

| Row | Retained fact |
| --- | --- |
| `impl-type owner=O declaration=D definition=S` | The selected implementation of an associated type. |
| `associated-type def=D type=T` | An associated type declaration's formal projection or an impl definition's type. |
| `associated-constant def=D type=T` | The member's declared type. |
| `result-contract def=D projection=T` | The trait member's formal result application. |
| `result-bound def=D index=I subject=T bound=B` | A result requirement in retained contract order, using rust-traits's predicate vocabulary. |
| `impl-constant owner=O declaration=D selected=S default=BOOL` | A validated impl's selected override or checked trait default. |
| `constant-use source=F:N definition=D arguments=[...]` | A typed associated use with complete lifetime, Self, type and const arguments. |
| `constant-dispatch declaration=D arguments=[...] selected=S arguments=[...]` | A completed value dispatch with the original and selected initializer's arguments. |
| `normalized-node source=F:N original=T result=U` | A retained original source type paired with its current normal form. |
| `normalized-definition def=D original=T result=U` | A retained original declaration template paired with its current normal form. |

Type/member records follow associated declaration order. Impl constants follow
impl and member order. Uses and normalized nodes sort by file/node identity;
normalized definitions sort by declaration identity. Completed value dispatches
sort by declaration and canonical argument identity. Generic argument spelling
uses the existing canonical writer. Hash iteration must not determine any row order.

For a minimal example, [this fixture](../../validation/suite/rust-trait-solving/tests/spec/contracts/associated-type-declarations/semantics/concrete.rs)
defines `trait A { type Out; }` and implements `A` for `u8` with `Out = u16`.
Its [expected output](../../validation/suite/rust-trait-solving/tests/spec/contracts/associated-type-declarations/semantics/concrete.rs.ref)
contains the records below.

```text
impl-type owner=16 declaration=15 definition=17
associated-type def=15 type=22
result-contract def=15 projection=22
result-bound def=15 index=0 subject=22 bound=sized
associated-type def=17 type=12
```

The preceding type and definition rows identify `22` as the trait's formal
projection and `12` as `u16`; the implementation mapping connects the declared
member to its selected definition. The expected output also includes the other
shared records and the exact count line.

The count line retains rust-traits's fields, then appends `type-members`,
`constant-members`, `result-contracts`, `result-bounds`, `impl-constants`,
`constant-uses`, `constant-dispatches`, `normalized-nodes` and
`normalized-definitions`, in that order. Each counts the corresponding added row.

A constant use is not necessarily a completed value dispatch: ordinary executable
uses may wait for specialization, whereas a declaration-time const argument may
already demand a selected initializer. Report only dispatches that actually exist.
A symbolic normal form may remain an opaque projection, including an unchanged
original/result identity. These records expose retained source and declaration
normalizations, not every transient internal fold. Keep their original types so
erased inputs and later proof obligations remain inspectable. Work counters are
not language decisions and must never be serialized into the grading contract.

The supplemental `--emit-lowir` lane is required. It runs complete body, lifetime,
ownership, destruction and layout checks before emitting the existing LowIR
contract. Selected associated values and methods must reach executable code through
the ordinary specialization pipeline. CPPGM remains the external LowIR-to-native
backend; neither CPPGM nor rustc may implement a Rust frontend phase.

Success exits 0 with newline-terminated stdout and empty stderr. Diagnosed
rejection exits 1 with empty stdout. Signals, timeouts, panics and exit 86 are
implementation failures, never acceptable negative language outcomes. Earlier
stage views and their committed byte contracts remain available.

## Run the tests

Run the rust-trait-solving test target from the repository root.

```sh
make validation FEATURES=rust-trait-solving
```

[The manifest](../../validation/suite/rust-trait-solving/tests/manifest.json) selects inspection and executable cases.
Use the [rust-procedural-lowering backend procedure](../rust-procedural-lowering/README.md#run-the-tests-and-an-executable)
to run executable examples. Exercise repeated subgoals and shared projections
to check that the implementation stays within its work limits.

rust-generic-bounds covers higher-ranked trait premises, generic associated types, opaque
types, and generic projection drop checking. rust-unsized-types and rust-trait-objects add unsized
execution and trait objects. rust-constant-evaluation adds const functions and general
statements in constant evaluation.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
