# Advanced generic relationships

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-generic-bounds/tests/) · [1,142 cases](../../validation/suite/rust-generic-bounds/tests/manifest.json)

Build on [rust-trait-solving](../rust-trait-solving/README.md) to check higher-ranked bounds, generic
associated types, opaque types, and generic destruction. Use Rust 1.101.0,
edition 2024, on Linux x86-64 with aborting panics, checked arithmetic,
and disabled debug assertions.

## Required implementation

rust-trait-solving supplies associated items, complete trait applications, ordinary predicates,
normalization and retained proof continuations. rust-generic-bounds adds quantified relationships,
associated type families and opaque types while preserving those proofs.

### Higher-ranked trait bounds

Check the parameter list of every `for<...>` before using the bound.
As in [rust-lifetimes](../rust-lifetimes/README.md), a lifetime introduced here cannot itself
have a bound. Compare the [trait](../../validation/suite/rust-generic-bounds/tests/spec/binders/trait-lifetime-reject.rs)
and [where-clause](../../validation/suite/rust-generic-bounds/tests/spec/binders/where-lifetime-reject.rs) forms.

Support trait-position binders (`T: for<'a> A<'a>`) and where-clause binders
(`for<'a> &'a T: A`). Respect their different lexical scopes. Resolve named
lifetimes once and retain canonical binder identities and complete subjects,
trait arguments and associated equalities. Equivalent binder renaming must not
change meaning; distinct slots and enclosing captures must not collapse.

Prove a universal obligation under fresh scoped universal lifetimes. A valid
implementation for only `'static`, or for one particular caller lifetime, does
not establish a bound for every lifetime. Using a universal caller assumption
instantiates it for the requested application; it does not grant the caller a
new universal assumption or equate unrelated lifetimes. Preserve correlations
across multiple bound lifetimes, associated results and nested callable binders.

Check the bounds of nested types even in an unused
[where clause](../../validation/suite/rust-generic-bounds/tests/spec/binders/nested/predicate.rs) or impl header.
For `Option<Window<T>>` where `Window` requires `T: for<'a> Read<'a>`,
compare a [universal impl](../../validation/suite/rust-generic-bounds/tests/spec/binders/nested/impl-all.rs) with
[one for `'static`](../../validation/suite/rust-generic-bounds/tests/spec/binders/nested/impl-static.rs). Reject
[a binder used only in an associated equality's result](../../validation/suite/rust-generic-bounds/tests/spec/binders/nested/missing-input.rs).
Its lifetime must also appear in the trait's inputs.
A projection's own inputs do not count: the value of `S::Item<'a>` need not name
`'a`, so [`for<'a> Fn(S::Item<'a>) -> S::Item<'a>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-projected-output-reject/main.rs)
is an error too.

A quantified equality determines a callee parameter the same way when its
result does not name the binder's lifetimes: `F: for<'a> Apply<&'a T, Out = X>`
infers `X` from the normal form of `<F as Apply<&'a T>>::Out` for a fresh `'a`,
and the call still proves the clause for every lifetime. If the value names the
bound lifetime, a parameter can still be
[the rest of it](../../validation/suite/rust-generic-bounds/tests/spec/hosted-rest-of-a-quantified-equality/main.rs):
`Out = Part<'a, R>` gives `R`, with the lifetimes that it has there. Two errors are
easy to make: an `R` that is `'static`, and one that no longer keeps its borrow
alive. A caller premise whose
result names the bound lifetime, as `Out = &'a u8`, supplies no single `X` and
rejects (`tests/spec/binders/equality-arguments/`). A result borrowing
[an outer lifetime](../../validation/suite/rust-generic-bounds/tests/spec/binders/equality-arguments/outer-result.rs)
can determine `X`, since every choice of the inner lifetime gives the
same result. A clause that settles an
open input, as `F: for<'a> Apply<&'a Pair>` does for `f.apply(&value)`, gives
the input a fresh lifetime for each bound one, never `'static`, and the
borrowed argument then coerces to it.

During method lookup, a blanket implementation can have open arguments
and still require a trait that its receiver cannot satisfy. For example,
a shared method requiring `F: for<'a> Accept<&'a A>` cannot hide a mutable
method on a generic `F` with no such implementation or caller bound. When
the bound holds, keep the shared method in the usual lookup order
(`tests/spec/binders/method-lookup/`).

When a quantified bound's trait has a supertrait with a binder of its own,
[keep the two binders apart](../../validation/suite/rust-generic-bounds/tests/spec/hosted-nested-quantified-supertraits/main.rs):
`T: for<'b> Reads<'b>` with `trait Reads<'b>: for<'a> Joins<'a, 'b>` gives
`T: for<'a, 'b> Joins<'a, 'b>`. Numbering the lifetimes of each binder from
zero would give `Joins<'x, 'x>` instead.

A supertrait can also be a lifetime. With `trait Value<'heap>: 'heap`, the bound
`T: for<'heap> Value<'heap>` says that `T` outlives every lifetime, so
[`T: 'static` holds](../../validation/suite/rust-generic-bounds/tests/spec/hosted-types-that-outlive-every-lifetime/main.rs).
`T: Value<'x>` gives only `T: 'x`.

The same care applies when a clause of an implementation
[has a binder below the goal's](../../validation/suite/rust-generic-bounds/tests/spec/hosted-clauses-below-binders/main.rs).
`F: for<'kept> Picks<'kept>` asks an implementation with the clause `F: for<'now>
Fn(&'now str, &'kept str) -> &'kept str` about two placeholders, and a function
that returns its first argument fails. What the implementation chooses once, it
chooses before the inner binder: its own lifetime `'one` in `for<'each>
Joins<'each, 'one>`, or the type `R` in `for<'each> Fn(&'each str) -> R`, cannot
name `'each`. It can name the goal's lifetimes, so `T` in `F: Fn(&'text str) ->
(usize, T)` may borrow for `'text`.

A clause without parameters, `where [()]: Never`, must hold where it is written.
[Below a binder](../../validation/suite/rust-generic-bounds/tests/spec/hosted-clauses-for-no-type/main.rs)
it is for each use to prove, even if it names none of the binder's lifetimes. So
`impl Unpin for DoorTemplate where for<'any> [()]: Never {}` is valid and states
that the type is not `Unpin`. An implementation for every `T: Unpin` leaves it
out then, and it may have one of its own.

A constraint can name an associated type that [such a supertrait](../../validation/suite/rust-generic-bounds/tests/spec/hosted-quantified-supertrait-constraints/main.rs)
declares. With `trait Owned: for<'a> Decode<'a>`, the bound `T: Owned<Error =
Failed>` states the equality for every `'a`. The shorthand `T::Error` names no
single lifetime: infer it in a body and reject the shorthand in a signature.
A signature may use it if [no lifetime of the binder](../../validation/suite/rust-generic-bounds/tests/spec/hosted-shorthands-through-supertraits/main.rs)
reaches the supertrait that declares the type. With `trait Keyed<'a>: Adapter`
and `T: for<'a> Keyed<'a>`, `T::Links` is `<T as Adapter>::Links`. The bound's
arguments give those of the supertrait, in a body also if they are projections
that are not normalized yet.

A constraint's bound can have a [binder of its own](../../validation/suite/rust-generic-bounds/tests/spec/hosted-binders-in-constraints/main.rs).
`T: for<'a> Decode<'a, Error: for<'x> PartialEq<&'x u8>>` is one clause for the
lifetimes of both binders, `for<'a, 'x> <T as Decode<'a>>::Error: PartialEq<&'x u8>`.
Only a where-clause with a binder may not have another at a bound, as in `for<'a>
T: for<'b> Decode<'b>`.

Where a signature or a body needs `<L as Lend<'z>>::Item: Tag`, a
[clause for every lifetime](../../validation/suite/rust-generic-bounds/tests/spec/hosted-quantified-associated-types/main.rs)
such as `for<'a> <L as Lend<'a>>::Item: Tag` proves it with `'z` for `'a`. The
same holds for `Copy`: under `L: for<'a> Lend<'a, Item: Copy>` a value of type
`<L as Lend<'z>>::Item` is copied, not moved.

A trait's clause on [one of its own associated types](../../validation/suite/rust-generic-bounds/tests/spec/hosted-clauses-on-associated-types/main.rs)
is a bound of that type, which every use of the trait assumes: `where Self::Part:
Shape, <Self::Part as Shape>::Unit: Copy` with `type Part`. This holds only for
the trait applied to its own parameters. A clause on a supertrait's associated
type, or one such as `for<'b> <Self as Lend<'b>>::Item: Clone` in `trait
Lend<'a>`, has to be proved wherever the trait is named. A constraint in the
supertrait list, `trait Copied: Shape<Unit: Copy>`, is assumed.
A type with lifetimes of its own needs
[a different quantified one for each](../../validation/suite/rust-generic-bounds/tests/spec/hosted-clauses-on-generic-associated-types/main.rs):
`for<'a> Self::View<'a>: Copy` is a bound of `View`. With `type Pair<'a, 'b>`,
`for<'a> Self::Pair<'a, 'a>: Copy` is none.

The types in a clause must be well formed: `F: Fn(Batch<T>)` with `struct Batch<T:
Unit>` needs `T: Unit`. An argument of the clause that
[names one of its quantified lifetimes](../../validation/suite/rust-generic-bounds/tests/spec/hosted-arguments-under-quantified-lifetimes/main.rs)
is not checked there. The inputs of `Fn` are one argument, a tuple, so `F:
Fn(&u8, Batch<T>)` is accepted without `T: Unit`. The inputs of a closure and the
arguments of a call through `F` are checked instead. A clause may rely on the
other bounds of its item. Those of a [tuple struct](../../validation/suite/rust-generic-bounds/tests/spec/hosted-clauses-of-tuple-structs/main.rs),
written after its fields, hold for its constructor as well.
A tuple needs sized parts. In a trait, `F: FnOnce(Self, T)` is therefore an error
unless [the method's clauses make `Self` sized](../../validation/suite/rust-generic-bounds/tests/spec/hosted-sized-self-in-clauses/main.rs),
as `Self: Sized` or `Self: Copy` does. It may stand after the clause that needs it.

A [supertrait](../../validation/suite/rust-generic-bounds/tests/spec/contracts/projected-supertrait-inputs/) can
supply `for<'a> Accept<&'a Self::Input>`. When an inherited equality
fixes `Input = Self`, a receiver of type `T` accepts `&T` at each
borrow lifetime. This also applies when `T` is itself an associated
type. Keep the lifetime bound by the same clause when substituting
the input type.

For a [method chain](../../validation/suite/rust-generic-bounds/tests/spec/contracts/projected-supertrait-results/),
a bound such as `for<'a> Read<&'a Self::Input, Result = Self>` also
fixes the first call's result. Use the same input equality when
matching this result, even if the receiver is a nested associated
type. Without the result equality, the second call needs separate
evidence that the first result supports it.

In [a default method](../../validation/suite/rust-generic-bounds/tests/spec/contracts/projected-static-methods/),
the call `Self::Base::read()` can rely on bounds inherited through
`Base`. If `Base: Entry` and `Entry: Reader`, the associated type
meets `Reader`'s requirements, including equalities that hold for
every input lifetime. Check the same requirements at the selected
implementation of `Entry`.

Coherence reads a quantified premise the same way. A type satisfies
`F: for<'a> Callable<(&'a T,)>` only if it satisfies every instance, and
lifetimes never separate impl headers, so a type with no possible
`Callable<(&'static T,)>` implementation refutes the premise and that blanket
header stays disjoint from the type's own impl. An instance that another crate
could still implement, as `Callable<&'a Local>` for a downstream `Local`, does
not refute it (`tests/spec/binders/quantified-coherence/`).

A type formed inside a binder owes no outlives requirement to the binder's own
lifetimes. In `for<'a> &'a R: Reader<Item = <&'a L as Reader>::Item>`, the
projection's input `&'a L` does not require `L: 'a`; each application that
instantiates the clause forms its own inputs. A lifetime from outside the
binder keeps its requirement, so `<&'b L as Reader>::Item` there still needs
`L: 'b` (`tests/spec/binders/projection-formation/`).
Treat what a trait requires of its own parameters in the same way. With
`trait Show<'a, T: 'a>`, the declaration
[`type Way: for<'a> Show<'a, Self>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-requirements-of-quantified-bounds/main.rs)
asks for no proof of `Self: 'a`. An implementation has to meet the bound for
every `'a`, so `Self` cannot borrow there.

The same rule covers a [generic view](../../validation/suite/rust-generic-bounds/tests/spec/binders/projected-views/)
such as `View<&'a mut T>` in a higher-ranked bound. If an associated
type of the view supplies a default type argument, selecting its impl
can rely on the borrow being valid for each use of `'a`. Check every
other requirement of the impl, including bounds on `T`.

When comparing a method with its trait declaration, keep the implementation's
quantified premises available under the method's own lifetime binders. For
example, if a tuple decodes each argument through `T: Decode<'a>`, the bound
`T: for<'x> Decode<'x>` lets the method spell out the tuple of decoded values.
The method's `'a` remains independent of the receiver borrow and cannot be
replaced with `'static`
([method arguments](../../validation/suite/rust-generic-bounds/tests/spec/binders/method-arguments/)).

Support quantified premises in function and nominal contracts, implementation
conditions, supertraits and associated result bounds. Check unused declarations
and impl conformance as well as demanded calls. A caller bound may justify a
body operation only in that caller's environment. Preserve quantified proof
scopes through normalization, header waits, specialization and concrete body
instance validation. A semantic inspection alone is not a completed region proof.

Check a [written aggregate type](../../validation/suite/rust-generic-bounds/tests/spec/binders/nominal-uses/) even
when no constructor runs. If `Row<T>` requires `T: for<'a> Read<'a>`,
then a parameter, field, constant or unused local of that type needs
the same proof. For `Row<_>`, wait until later field reads or assignments
determine the argument. Check it in the caller's scope, including any
higher-ranked bounds on the caller. An implementation for `'static`
alone cannot satisfy this requirement.

If you declare a library trait when a body or a signature first needs it,
its implementations can change what you proved so far. Forget those proofs,
but keep the uses that still wait for their check. A method with the receiver
[`self: Rc<Self>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-bound-with-receiver-reject/main.rs)
must not hide a wrong `Need<String>` in an earlier signature, nor a
[coercion of `&T`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-bound-after-coercion-reject/main.rs)
one in a later body.

Use user-defined traits and scalar or reference programs to exercise these
rules. Later assignments cover trait objects, closures, and library iterators.
See the pinned
[trait-bound rules](../../validation/suite/rust-course/reference/src/trait-bounds.md#higher-ranked-trait-bounds).

### Generic associated type families

Support lifetime, type and const parameters on associated type declarations and
impl definitions. A projection retains its declaring trait/member, complete Self
and trait inputs, and separate family arguments. Validate arity, parameter kinds,
visibility, result bounds and each family's where clauses, including unused impls.
A definition cannot strengthen the declared application requirements.
A type has to [write the family's lifetimes](../../validation/suite/rust-generic-bounds/tests/spec/hosted-families-write-their-lifetimes/main.rs),
if only as `T::Words<'_>`. `T::Words` is an error there, although a struct may
leave its lifetimes out. In the path of a value, `T::Words::new(text)`, a family
may leave out all of its arguments, but not some of them.

Check each [family's result bounds](../../validation/suite/rust-generic-bounds/tests/spec/families/member-bounds/)
under its own parameter bounds and where clauses. For example,
`type Map<K>: Lookup<K::Id> where K: Key` can use the associated type
`Id` from `Key`. The clause applies only to `Map`.
The clauses of the impl count as well. With `where S::Row: Clone`, a family
`type Page<'a>: Clone` can be
[defined as `Option<S::Row>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-results-by-clause/main.rs).
The same clause on [another family](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-results-by-clause-reject/main.rs)
of the impl proves nothing.
If the declaration says `type Context<R: Role>: 'static`, the definition
`Link<R>` keeps to it when [the trait `Role` is declared `'static`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-lifetimes-from-supertraits/main.rs).
Before you compare a definition's clauses with the declared ones, replace
[the trait's types by the impl's](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-clauses-on-own-types/main.rs).
With `type Item = T`, `where Self::Item: Clone` and `where T: Clone` are the same.
The impl's header also implies lifetime bounds, which the definition may use. An
impl for `&'a T` shows `T: 'a`, which
[`type With<'b> = T::Rows<'a>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-families-by-implied-bounds/main.rs)
can need.
The impl's lifetime bounds count in the same way. With `N: Show + 'static`, the
definition [`type Output<'a> = N::Line<'a>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-families-under-impl-lifetimes/main.rs)
meets the `where Self: 'a` of `Show::Line`.
[What its trait bounds imply](../../validation/suite/rust-generic-bounds/tests/spec/hosted-families-under-implied-lifetimes/main.rs)
counts too: `T: Element` gives `T: 'static` if the trait is declared as
`trait Element: 'static`.
A [family equality](../../validation/suite/rust-generic-bounds/tests/spec/families/member-bounds/borrow.rs) that
borrows `Self::Word` for `'a` can use the family's own `Self::Word: 'a`
clause. Reject the equality if that [bound is missing](../../validation/suite/rust-generic-bounds/tests/spec/families/member-bounds/borrow-reject.rs)
and no other premise proves it.

Use the enclosing impl's equalities together with the family's own bounds.
For example, [`T: View<Item = u8>`](../../validation/suite/rust-generic-bounds/tests/spec/families/sized-equality.rs)
proves that a family defined as `T::Item` satisfies its default `Sized`
requirement even if `View` permits unsized items.

Apply those equalities inside composite results as well. For a
[family returning `(X::Out, u16)`](../../validation/suite/rust-generic-bounds/tests/spec/families/tuple-result.rs),
the family's own `X: Slot<Out = u8>` determines the first element.
Use the resulting pair both when checking `Copy` at the definition
and when a caller uses the selected type.

A family's equality also decides [the trait's other bounds](../../validation/suite/rust-generic-bounds/tests/spec/hosted-families-decide-bounds/main.rs).
With `type Row<'a>: Keyed<Key = Self::Key>`, an index that
`for<'a> Finds<<Self::Row<'a> as Keyed>::Key>` is for a caller one that
`Finds<T::Key>`. Normalize the arguments of a declared bound before you compare
them with a goal, also by [what the caller's clauses say](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-bounds-in-normal-form/main.rs):
under `S: Store<Id = u32>`, `type View<'a>: Reads<Self::Id>` is a `Reads<u32>`.

If such a bound has a binder of its own, as in
`type Page<'b>: for<'a> Opens<'a, Text = Self::Text<'a>>`, give its lifetimes
[the values of the goal](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-bounds-keep-lifetimes/main.rs).
A page opened for `'x` gives a `B::Text<'x>`, and the page stays borrowed as
long as that text is used. Without this link, safe code can read a page after it
was dropped.

Each written use of a family must also meet the bounds on the family's own
parameters. For `type Buffer<T: Clone>`, prove them where the use stands, with
the clauses of that item. In a generic impl,
[`where T::Lane: Clone`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-argument-bounds/main.rs)
is what allows `Buffer<T::Lane>` in the header, in an associated type or in a
field, while [`T: Clone`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-argument-bounds-reject/main.rs)
says nothing about `T::Lane`. If you check a header before you have read every
impl, keep a use that fails and check it again at the end. The impl that
proves its bound can come later in the file.

The signature of a function that you call, or [turn into a pointer](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-clauses-in-signatures/main.rs),
can apply a family to another associated type, as in
`Ref<'static, Self::Target>` of `type Ref<'a, T: 'a>`. Normalize the argument
before you require the clause. Under `R: Readable<Target = Vec<V>>`,
`V: 'static` is what it needs, while `R::Target: 'static` by itself has no proof.

A path may leave the family's arguments out where an expression follows, as in
[`<Lists as Shelf>::Of::new()`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-inferred-family-arguments/main.rs),
and a type in a body may write `_` for them. Infer them as you would those of a
generic function. The family's clauses are then obligations of the body: with
`type Rule<F: Fn(u8) -> u32>`, the clause gives a closure its signature.
A [struct literal or pattern](../../validation/suite/rust-generic-bounds/tests/spec/hosted-literals-of-family-members/main.rs)
such as `Self::Entry { key, value }` leaves them to its fields in the same way.
The region check infers what such a path leaves out as well. In
`let mut queue = F::Queue::new();` [both arguments of `Queue<'f, T>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-paths-infer-lifetimes/main.rs)
get fresh lifetimes, also those within an inferred `T = &str`, and the later
uses of `queue` constrain them.

An argument of a family can tell a [type parameter of the call](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-arguments-of-stores/main.rs).
For `fn store<P: Place, S>(_: &mut P::Store<S>, _: S)`, a first argument of type
`&mut P::Store<&Key>` makes `S` a `&Key`. Settle this before you look at the next
argument: a `&mut Key` is then coerced and does not become `S` itself.

A clause can determine whose family is meant. If a call needs
`S: for<'a> Stores<X::Row<'a>>` with an open `X` and the caller has just
`S: for<'a> Stores<B::Row<'a>>`, [`X` is `B`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-quantified-clauses-decide-types/main.rs):
compare the two projections argument by argument. Do so only for a projection
that names a lifetime of the binder. Any other may have a value that says
nothing of its owner, so `S: Stores<B::Flat>` leaves the `X` of `X::Flat` open.

A struct literal or a pattern can
[name its struct by an associated type](../../validation/suite/rust-generic-bounds/tests/spec/hosted-literals-of-named-families/main.rs)
of `Self`. It then has the lifetimes of that type, not those of `Self`. In an
impl for `Local<'a>` with `type Of<'b> = Local<'b>`, infer the `'b` of
`Self::Of { address }` from the fields. `Self { address }` is a `Local<'a>`.

Compare an impl method's signature with the trait's
[after every impl header is read](../../validation/suite/rust-generic-bounds/tests/spec/hosted-later-blanket-impls/main.rs). The trait may say
`<Self::Service as Call>::Future`, and the impl that gives this type may stand
further down. The method's clauses may name
[the impl's types](../../validation/suite/rust-generic-bounds/tests/spec/hosted-method-clauses-of-the-trait/main.rs) where the trait names a
projection: with `type Point = Edwards`, `J::Item: Borrow<Edwards>` is the
trait's `J::Item: Borrow<Self::Point>`. Normalize the trait's clauses for the
impl before you compare, and match them up by subject as well as by trait.
Normalize both signatures too. In an impl for `&'a C` with
[`type Iter<'b> = C::Iter<'a>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-families-of-borrowed-collections/main.rs),
the method's `Self::Iter<'_>` and the trait's are both `C::Iter<'a>`, whatever
lifetime each of them has written.

Apply the pinned rules for required where clauses on GAT declarations, including
requirements inferred from method uses, their intersection across multiple uses
and propagation through associated result bounds. Do not assume every GAT needs
`Self: 'a`, or omit a required clause because the current impl happens to work.
Use the retained typed signatures and contracts to compute these requirements.
For `fn view<'a>(&'a self) -> Self::View<'a, Self::Id<u16>>`, the
[projected argument](../../validation/suite/rust-generic-bounds/tests/spec/families/required/projected-argument.rs)
outlives the borrow. The declaration of `View<'a, T>` therefore requires
both `Self: 'a` and `T: 'a`.

A struct needs no such clause: a field `&'a T` implies `T: 'a`, and a field that
is another struct brings what that struct requires of its arguments. Repeat this
until nothing is added. It never ends for
[a list that stores itself](../../validation/suite/rust-generic-bounds/tests/spec/hosted-implied-bounds-without-end/main.rs)
for `T::Below` next to a `&'a T`, which requires `T::Below: 'a`, then
`<T::Below as Layer>::Below: 'a` and so on. Report an error after a fixed number
of rounds.

An associated type in a signature implies what its trait requires. With `trait
Pick<'a, T: 'a>`, a function that
[returns an `I::Out` of `I: Pick<'a, T>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-bounds-implied-by-projections/main.rs)
may assume `T: 'a`. The clause `I: Pick<'a, T>` alone implies nothing: without
such an input or result, the function must state `T: 'a` itself. The bounds of an
associated type hold in the trait's own context. `type Line<'l>: Iterator<Item =
&'l C>` in `trait Lines<C: Content>` is well formed if `Content` is `'static`.

A declaration can need a bound that
[another clause of it supplies](../../validation/suite/rust-generic-bounds/tests/spec/hosted-bounds-of-bounded-types/main.rs). If `Accumulator`
requires `<Self as Radix>::Item: Register`, then `type Access:
Accumulator<Item = Self::Memory>` needs `Memory: Register`, which the bound on
`Memory` states.

A constraint can also bound an associated type by a lifetime. Treat
[`T: Load<Out: 'static>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-constraint-lifetime-bounds/main.rs)
as the clause `<T as Load>::Out: 'static`: the body assumes it, so check it at
every use of the function, type or impl. Without that check, safe code can keep
a reference to a freed value. In a trait's supertraits, as in `trait Lasting:
Load<Out: 'static>`, check the constraint at each impl. The bound `T: Lasting`
then implies it.

A constraint can also say that an associated type is sized. In
[`impl<T: Handle<Entity: Sized>> Resolve<T> for Arena<T::Entity>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-headers-sized-by-constraints/main.rs),
only the impl's own bound allows `T::Entity` as an argument of `Arena`. Read all
bounds of an item before you check the sizes of the types in its header.

A bound cannot imply it for a type that it states itself. For
[`T: Lasting<Out = V>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-constraints-of-supertraits/main.rs),
the body may assume `V: 'static`, but `T: Lasting<Out = &'x str>` needs `'x:
'static` where it is written. An object type `dyn Lasting<Out = &'x str>` can be
named without that. Check it where a member of `Lasting` is used on the object.

The trait itself holds where you check its clauses, and with it all that its
associated types declare. For `trait Table: Index<usize, Output =
Entry<Self::Key>>`, the bound in `type Key: Key` proves what `Entry<K: Key>`
asks for
([supertraits, where clauses and parameters](../../validation/suite/rust-generic-bounds/tests/spec/hosted-supertraits-of-bounded-types/main.rs)).

An impl's own projection has the bounds that the trait declares of it, even if
its value is [a projection of a parameter](../../validation/suite/rust-generic-bounds/tests/spec/hosted-projection-through-own-impl/main.rs).
In `type Error = I::Error;`, the bounds come from the trait's declaration of
`Error`. The impl of the trait must hold first.

A clause on one application of a family can bring supertraits that name a member
of it. Take `type Reader<'a>: Reader<'a, Codec = Self>` and `trait Reader<'a>:
From<&'a <Self::Codec as Codec>::Input>`. Where `C::Reader<'a>: Skip<'a>` is the
only clause, [the family's declaration](../../validation/suite/rust-generic-bounds/tests/spec/hosted-members-of-family-applications/main.rs)
gives `Codec` its value, `C`. Normalize the premises with it, else
`C::Reader::from(input)` does not accept a `&'a C::Input`.

A projection outlives a lifetime when every input of its application does, even
when no bound states it. Apply this in impl headers and associated definitions
as well as in bodies, including a family application whose Self is itself a
projection, such as `<<N as Divide<M>>::Output as Size>::Storage<T>`.

A where clause on a projection holds [as it is written](../../validation/suite/rust-generic-bounds/tests/spec/alias-clauses/accepted/clauses.rs).
`S::Out<'y>: 'static` says nothing of `S::Out<'x>`, and `for<'a> S::Out<'a>: 'a`
gives `S::Out<'x>: 'x`, not `'static`. In a body, `S::Out<'_>` may name a
lifetime that is still inferred. Do not make it equal the clause's: record the
requirement, solve the body's lifetimes, then ask whether one clause or all
components of the projection give the bound.

The [hidden type of an `impl Trait`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-projections-in-hidden-types/main.rs)
names inferred lifetimes too, and each must be a captured one or `'static`. A
projection with such a lifetime can be required to outlive it. Ask for the
projection's bounds in the same way when you choose the captured lifetime.
Without them, no lifetime is permitted.

In a [higher-ranked requirement](../../validation/suite/rust-generic-bounds/tests/spec/contracts/quantified-projection-lifetimes/),
`for<'a> View<&'a Self>` can require a projected field to outlive
every choice of `'a`. When each input to the projection is `'static`,
the field meets that requirement. A borrow valid for one call
does not establish it for every lifetime.

Normalize each demanded family application with its own complete substitutions
and proof environment. Repeated applications may share structural work; a result
from one family argument or caller must not authorize another. Associated outputs
remain non-injective. In a generic body, passing `M::Value<E>` to a
parameter `M::Value<T>` can identify `T` as `E` while both uses retain
the same abstract family and parent. A different parent cannot supply
that argument, and a concrete implementation whose output is always `()`
leaves the input unknown
([examples](../../validation/suite/rust-generic-bounds/tests/spec/families/rigid-inputs/cases/lowir/)).

[Borrowed results](../../validation/suite/rust-generic-bounds/tests/spec/families/borrowed-results/) can be used
before all the inputs to a family are known. A method call or field
access can rely on the record type of a uniquely matching implementation
while a later annotation still determines a numeric parameter. Check the
implementation's bounds after inference and keep the receiver's lifetime
on the result.

An associated type's bound can equate one family with another, as `type Column:
for<'x> Column<Value<'x> = Self::Physical<'x>>` does. A clause
[on either name](../../validation/suite/rust-generic-bounds/tests/spec/hosted-clauses-on-values-of-families/main.rs)
is then a clause on both: normalize the type of `<K::Column as Column>::Value<'a>:
AsRef<[u8]>` by the trait's bounds, although no clause of the function lists that
equality.

A family application's declared bounds hold wherever its
application requirements do, without becoming premises of the scope. Like
premises, they take precedence over impl headers: a blanket impl whose header
also matches the rigid application does not normalize the outputs of a trait
those bounds already implement. They also say what the application's methods
take: under `type Queue<T>: Push<T>`, an `S::Queue<&str>` takes a `&str` and
[a `&String` coerces to it](../../validation/suite/rust-generic-bounds/tests/spec/hosted-family-bounds-convert-inputs/main.rs).
An unused generic definition still has to
establish its result contract. Associated type defaults and inherent associated
types remain outside the pinned stable profile. See
[associated types](../../validation/suite/rust-course/reference/src/items/associated-items.md#associated-types).

### Opaque types and capture

Support argument-position `impl Trait` as an anonymous generic parameter, with
its proper call-site generic argument rules. It can also stand in a
[bound of a generic parameter](../../validation/suite/rust-generic-bounds/tests/spec/hosted-anonymous-types-in-bounds/main.rs)
of a function or an impl, as in `I: IntoIterator<Item = impl Debug>`, but not in
a where-clause or in the parameters of a struct. Support return-position `impl Trait`
in free/inherent functions and trait methods. Give each opaque declaration its
own identity and checked hidden concrete type; callers use the published bounds.
A matching hidden representation does not make two opaque declarations equal.
Return values must establish one compatible hidden type and satisfy its declared
bounds through ordinary body typing.
An opaque type can be any part of the result, as the
[element of an array](../../validation/suite/rust-generic-bounds/tests/spec/hosted-opaque-arrays/main.rs).

Bounds also tell which borrows a live value of an opaque type or a projection
[keeps](../../validation/suite/rust-generic-bounds/tests/spec/live-bounds/accepted/bounded.rs).
Everything a value of type `X: 'a` holds outlives `'a`, so it keeps `'a` alone,
and one of type `X: 'static` keeps nothing. Without a bound it keeps every
argument. Under several bounds it holds only lifetime arguments known to outlive
each of them: `impl Copy + 'a + 'b` keeps neither `'a` nor `'b` unless one
outlives the other. A [type argument](../../validation/suite/rust-generic-bounds/tests/spec/live-bounds/rejected/type-argument.rs)
that names a lifetime is different: the value may hold a projection of it, which
no bound of the declaration mentions. Keep every argument then. Rust 1.101
accepts that program and reads a dead value.

Use the [public bound](../../validation/suite/rust-generic-bounds/tests/spec/opaque/bound-inputs/element.rs)
of an opaque receiver to determine the argument coercion, even for a
projected return type. In the defining body, prove the result's bounds
before defaulting a [literal inside a constructor](../../validation/suite/rust-generic-bounds/tests/spec/opaque/bound-inputs/hidden-literal.rs).
A [higher-ranked bound](../../validation/suite/rust-generic-bounds/tests/spec/binders/argument-coercion/reborrow.rs)
opens a fresh lifetime for each call. Reborrow a mutable argument as shared
for that call and permit a later write when the borrow has ended.

A [default argument that uses `Self`](../../validation/suite/rust-generic-bounds/tests/spec/opaque/default-self/)
refers to the result itself. In `fn key(n: u32) -> impl Pair`, the
bound `Pair<Rhs = Self>` lets callers pair two results of `key`.
A result of a second function with the same bound has a different
identity. When proving the definition and selecting a concrete method,
replace both occurrences of the result with its hidden type. Apply
the same rule inside tuple arguments and respect an explicit `Rhs`.

Two calls to [the same producer](../../validation/suite/rust-generic-bounds/tests/spec/opaque/default-self/borrowed-direct.rs)
can capture different input lifetimes. Preserve each call's own borrows
when selecting the concrete method. This applies when the operand lies
inside a tuple and when a generic argument carries a borrow. A difference
in the producer or its input element type still matters.

An [adapter](../../validation/suite/rust-generic-bounds/tests/spec/opaque/item-borrows/borrow.rs) can require
`R: Read<Item = &'a T>` while the caller is still inferring `T`.
Use the producer's public `Read` bound during lookup. Once inference
settles, check the associated equality and the adapter's `Copy`
requirement. The [copied value](../../validation/suite/rust-generic-bounds/tests/spec/opaque/item-borrows/scope.rs)
can outlive its source. The [reader](../../validation/suite/rust-generic-bounds/tests/spec/opaque/item-borrows/late.rs)
retains the source borrow until the call.

A [nested iterator-like result](../../validation/suite/rust-generic-bounds/tests/spec/opaque/nested-pairs/) can
hide a chain of pairs. The public item bound still checks the lifetimes
of both inputs at each step. An unrelated shorter input cannot supply
the advertised borrow, and a generic input cannot become static.

A trait method's opaque result is the one of the selected implementation, over
that implementation's parameters. A clause may be all that determines one of
them, as `U` in `impl<U, F: FnOnce() -> U> Source for Made<F>`. Bind it
[from the clause](../../validation/suite/rust-generic-bounds/tests/spec/hosted-trait-results-under-clauses/main.rs)
before you use the result.
A parameter bound in this way may also be a projection of an opaque type.
`impl<R, I: Walk<Rest = R>> Steps for Checked<I>` applies to an
[`impl Walk<Entry = u8>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-impls-over-opaque-projections/main.rs),
although nothing says what its `Rest` is. The projection is in normal form
then. Bind `R` to it, and prove of it only what the bounds say.

A trait method's opaque result also names lifetimes of the implementation's method. Match them with
those of the trait's method
[by their places in the two lists](../../validation/suite/rust-generic-bounds/tests/spec/hosted-lifetimes-of-trait-method-results/main.rs),
early ones with early ones and late ones with late ones. In
`texts<'shelf, 'keys, K: 'keys>`, the bound makes `'keys` early although
`'shelf` is declared first. If the two trade places, the result borrows the keys
[in place of the shelf](../../validation/suite/rust-generic-bounds/tests/spec/hosted-trait-results-keep-the-receiver/main.rs), and safe
code can read a text after the end of its shelf.

An opaque type has the auto traits of its hidden type, under
[the lifetimes that a use gives](../../validation/suite/rust-generic-bounds/tests/spec/hosted-lifetimes-of-hidden-types/main.rs).
With `unsafe impl Send for Pinned<'static>`, a result that hides a `Pinned<'text>`
is `Send` when the caller's `'text` is `'static`. The body that defines the type
decides which of the captured lifetimes `Pinned` has, so the answer waits for the
region check of that body, and the requirement goes to the region check of the
caller. The rule also applies to a trait method declared with `-> impl Shown +
Send`, whose implementation returns such a type.
A caller that knows only the trait sees no hidden type. It has to rely on
[what the bounds promise](../../validation/suite/rust-generic-bounds/tests/spec/hosted-auto-traits-of-opaque-results/main.rs)
of the opaque type itself: `impl Job` is `Send` if `Send` is a supertrait of
`Job`, at any distance. `impl Iterator<Item: Send>` promises nothing for the
iterator, only for its items.

An implementation may write `-> impl Shown` for a method that the trait declares
with `+ Send`. Prove the missing bound for its hidden type, from
[all that the implementation may assume](../../validation/suite/rust-generic-bounds/tests/spec/hosted-results-that-share-keys/main.rs).
A result that holds a `&T::Key` is `Send` if `T::Key` is `Sync`. This can follow
from `type Key: Key` in the trait of `T` and `trait Key: Sync`.
If the hidden type is [an associated type of a parameter](../../validation/suite/rust-generic-bounds/tests/spec/hosted-auto-traits-of-hidden-members/main.rs),
normalize it under what the caller assumes: with `S: Source<Item = T>`, a hidden
`S::Item` is `Send` if `T` is.

An instance of a generic function selects implementations by the hidden type.
Store that type with the [binders of its function pointers and objects](../../validation/suite/rust-generic-bounds/tests/spec/hosted-hidden-types-keep-binders/main.rs).
`fn(&str)` and `fn(&'static str)` may each have an implementation. Without the
binders the instance takes the wrong one, and the program prints something else.

A bound of an opaque result can name [another opaque type](../../validation/suite/rust-generic-bounds/tests/spec/hosted-nested-opaque-results/main.rs),
as in `impl Iterator<Item = impl Debug>`. The one body defines both, and each
has its own captures. Find the inner hidden type by normalizing the associated
type of the outer one, and prove the bounds of both. For a trait method, each
implementation supplies both types.

An opaque type's bound can also bound the associated types, as in
[`impl Walk<Item: Debug + Copy>`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-bounds-within-opaque-bounds/main.rs).
A caller may use this of `<opaque as Walk>::Item` like a bound that the trait
declares of `Item`. Look for it at every level of a projection, as in
`impl Walk<Item: Walk<Item: Debug>>`. If you answer `Copy` and `Clone` by other
means than trait bounds, for example to tell a move from a copy, they have to
know these bounds too.

Only such bounds tell what [`walk(7).step().step()`](../../validation/suite/rust-generic-bounds/tests/spec/hosted-chains-of-open-results/main.rs)
gives while the `7` has no type. Each call asks about the result of the call
before it. Ask once at each level: two questions about the one before double the
work with every call.

Before edition 2024 an opaque result captures only
[the lifetimes that its bounds name](../../validation/suite/rust-generic-bounds/tests/spec/hosted-lifetimes-that-bounds-name/main.rs).
Collect them from the source of the bounds. With `type Step<'text> = usize`, the
bound `Fn(Step<'text>) -> char` captures `'text`, although `usize` has no
lifetime. An elided lifetime is the one of the signature, also inside
`Item: PartialEq<&str>`.

A bound can also name [what the file declares later](../../validation/suite/rust-generic-bounds/tests/spec/hosted-opaque-bounds/dep.rs):
an alias, the length of an array, a default argument. If you lower the bounds
twice, for example to find what a function captures before edition 2024, then
what the first time recorded about those declarations must stay valid.

A [generic constructor](../../validation/suite/rust-generic-bounds/tests/spec/opaque/adapter-inputs/value.rs)
can supply the hidden type. Use the declared trait bound to infer its
remaining arguments. For example, `impl Value<u8>` constrains `T` in
`Producer<T>` when `Producer<T>` implements `Value<T>`. A captured
lifetime does not prevent a caller from matching a type parameter
in a direct public bound. Check the complete bound afterwards.

An [unsuffixed literal](../../validation/suite/rust-generic-bounds/tests/spec/opaque/numeric-results/) can be
the hidden type. For example, if only `u16` implements `Number`,
returning `31` from `fn sample() -> impl Number` selects `u16`.
Apply the declared bounds before numeric fallback. When several integer
types remain possible, the default `i32` must satisfy every bound.

Compare [anonymous method inputs](../../validation/suite/rust-generic-bounds/tests/spec/opaque/method-equalities/)
under the trait's associated equalities. When an implementation repeats
`impl Feed<Item = Self::Part>`, the selected definition of `Part` also
fixes the anonymous parameter's item type. The method cannot demand
another item type.

A declared associated type can determine the hidden type's missing
argument. If a blanket implementation also matches the hidden type's
shape, check its premises before deciding which result to use
([example](../../validation/suite/rust-generic-bounds/tests/spec/opaque/competing-headers/cases/lowir/inferred.rs)).
A constant result leaves the argument undetermined. Check the selected
implementation's bounds after inferring the argument.

A blanket implementation can also apply to the
[opaque type itself](../../validation/suite/rust-generic-bounds/tests/spec/hosted-blanket-impls-of-opaque-types/main.rs).
An `impl Iterator + Clone` is `IntoIterator` through `impl<I: Iterator>
IntoIterator for I`, whose `IntoIter` is the opaque type again. A bound
`I::IntoIter: Clone` then asks what the opaque type promises.

At a call site, use an explicit associated equality on an opaque result
to infer a captured argument. In the [tag example](../../validation/suite/rust-generic-bounds/tests/spec/opaque/capture-equations/cases/lowir/tag.rs),
the consumer requires `View<u8, Tag = u16>` and the producer declares
`impl View<I, Tag = T>`. These bounds determine `I` and `T`. Omitting
`Tag = T` or returning a constant tag leaves `T` undetermined.

An opaque operand's declared result can also determine a method's
type argument. In [this pair](../../validation/suite/rust-generic-bounds/tests/spec/opaque/operand-equations/cases/lowir/pair.rs),
`after(sep, second)` supplies the output type needed by `and`.
Keep bounds for different inputs of the same trait distinct
([ambiguous tag](../../validation/suite/rust-generic-bounds/tests/spec/opaque/operand-equations/cases/lowir/ambiguous.rs)).

The [expected method result](../../validation/suite/rust-generic-bounds/tests/spec/opaque/receiver-results/cases/lowir/receiver.rs)
can determine a type parameter of the opaque receiver through its
declared associated equality. Match the trait arguments too. A
[blanket implementation](../../validation/suite/rust-generic-bounds/tests/spec/opaque/receiver-results/cases/lowir/blanket.rs)
of `Tag<u16>` cannot determine a type exposed only by `Tag<u8>`.

An equality such as `Output = Maybe<F::Output>` lets a
[method call](../../validation/suite/rust-generic-bounds/tests/spec/opaque/optional-results/cases/lowir/nested.rs)
on the result constrain the element type before all of `F` is known.
Resolve `F::Output` under the caller's bounds and check the element
type and its [borrow lifetime](../../validation/suite/rust-generic-bounds/tests/spec/opaque/optional-results/cases/lowir/escape.rs).

A later method argument can infer the generic argument of the function
that produced the opaque receiver. Use the public trait bound to connect
those inputs, even across an [adapter call](../../validation/suite/rust-generic-bounds/tests/spec/opaque/receiver-inputs/chained.rs).
Check the full bound, including associated type projections, when the
arguments are known.

Until then the result has [associated types of its own](../../validation/suite/rust-generic-bounds/tests/spec/hosted-parts-of-open-opaque-types/main.rs).
In `for port in arguments()? { listen(port) }` with a result `impl
IntoIterator<Item = T>`, only the body decides `T`. Nothing that `T` becomes
gives the result's `IntoIter` a definition, so use the bounds that
`IntoIterator` declares for it. They say that it is an iterator over `T`.

In [this input](../../validation/suite/rust-generic-bounds/tests/spec/opaque/anonymous-equalities/nested.rs),
`impl Source<Item = impl Value>` introduces two anonymous parameters.
The caller chooses the source, whose `Item` fixes the second parameter.
Check the `Value` bound for that item. An associated equality can in turn
contain another such equality. A positional argument such as
`impl Source<impl Value>` cannot introduce the inner parameter.

In this [parser call](../../validation/suite/rust-generic-bounds/tests/spec/opaque/projected-inputs/project.rs),
the method's input fixes the stream type, and the expected result fixes
the error type. Normalize `Input::Slice` from the public parser bound
using that stream. A caller cannot request a different slice type or
extend its lifetime.

The same inference applies to a [forwarded opaque result](../../validation/suite/rust-generic-bounds/tests/spec/opaque/forwarded-inputs/direct.rs).
If the declared result is `impl Produce<T>` and the returned call produces
`impl Produce<U>`, the shared trait bound can determine `U`. Check the
producer's requirements on that argument and the caller's full return
contract.

A [forwarder](../../validation/suite/rust-generic-bounds/tests/spec/opaque/forwarded-equations/cases/lowir/direct.rs)
may also fix the producer's type arguments through public equations
such as `Output = u8` and `Error = E`. Apply the same rule to a
[structured result](../../validation/suite/rust-generic-bounds/tests/spec/opaque/forwarded-equations/cases/lowir/nested.rs).
An equation omitted from the producer's public bound cannot supply
an argument.

For a [pair of opaque values](../../validation/suite/rust-generic-bounds/tests/spec/opaque/primitive-results/cases/lowir/pair.rs),
a public `Output = u8` determines a type argument of `pair`. The enclosing
return type can determine the error type of both operands later. Reject
[an incompatible error type](../../validation/suite/rust-generic-bounds/tests/spec/opaque/primitive-results/cases/lowir/wrong-error.rs).
When the returned call supplies a different error type from the one
promised by `impl Parser<..., Error = E>`, report the mismatch at the
declared return bound. Inserting another adapter inside the call must
leave that location unchanged.

Implement edition-2024 generic capture and explicit `use<...>` capture bounds
under the pinned rules. Preserve type, const and lifetime capture, including
nested binders and implicit trait Self. Diagnose excluded captures and malformed
capture lists. Hidden types become available to concrete layout, destruction and
lowering only through the checked defining context and complete substitutions;
they must not leak back into generic caller inference.

Type-alias `impl Trait`, local/field opaque type syntax and unstable associated
opaque definitions are not part of this stable profile. Async opaque state and
closure construction remain later assignments. Exercise opaque results first
with ordinary structs, references and user traits. See
[`impl Trait` and capture](../../validation/suite/rust-course/reference/src/types/impl-trait.md).

### Variance and generic destruction

Extend the existing variance, outlives and destruction machinery to the new
binder, family and opaque identities. Reuse declared field structure for variance
and checked normalized storage for execution. Keep covariance, contravariance
and invariance distinct, and preserve nested callable binder depth. A projection
or opaque result is not a structural promise about its inputs.

Complete generic drop checking for the supported safe source profile. Retain the
required lifetime/type dependencies of actual owned storage and selected drop
behavior through family normalization and hidden-type substitution. Preserve
initialization, conditional cleanup, borrow validity and destruction order from
earlier stages. Check outlives requirements in the actual caller environment,
including for inputs erased by normalization.

When a [temporary receiver](../../validation/suite/rust-generic-bounds/tests/spec/dropck/temporary-receivers/tail.rs)
produces an opaque value, run the value's destructor before ending
its borrow of that receiver. A value stored beyond the statement
still needs a valid borrow for its entire lifetime.

Library hooks such as PhantomData and UnsafeCell, unstable `may_dangle` promises,
unsafe operations and trait-object destruction are separate responsibilities.
Do not require them implicitly in the first safe generic controls. The existing
[variance rules](../../validation/suite/rust-course/reference/src/subtyping.md) remain authoritative for
the supported constructors.

When an aggregate needs destruction, follow its owned fields through
[nested tuples](../../validation/suite/rust-generic-bounds/tests/spec/dropck/opaque-tuple-nested.rs). A public
opaque field can keep its captured lifetime live even when it promises
`Copy`. Compare [the same borrow without a destructor](../../validation/suite/rust-generic-bounds/tests/spec/dropck/opaque-tuple-valid.rs)
and [a plain reference](../../validation/suite/rust-generic-bounds/tests/spec/dropck/opaque-tuple-shared.rs).

## Command-line interface

```text
rustgm --emit-generic-semantics [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
rustgm --emit-lowir [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
```

Use rust-procedural-lowering's input and output options. The inspection command reports
retained typed facts. Keep rust-traits and rust-trait-solving's existing inspection formats.
Use the complete proof and lowering pipeline in LowIR mode.

## Output format

Begin the inspection with `generic-semantics 1`. Use the following records.

- First come rust-traits's type, definition, owner, parameter, predicate, implementation,
  dispatch and pending lifetime records, then rust-trait-solving's associated member, constant
  and normalization records. Quantified predicates use `forall=<quantifier-id>`
  in place of an ordinary predicate. Type rows expose opaque identities with
  their complete mixed capture arguments and projections with separate family
  arguments. All identifiers retain their typed arena identity.
- `quantifier <id> regions=<count> <predicate>` records each canonical quantified
  clause in arena order. Bound lifetime spelling follows the existing type view;
  binder depth and slot distinguish local names from enclosing captures.
- `family def=<id> captures=<count> regions=<count> complete=<bool>` introduces
  a family, sorted by definition identity. Its `family-bound def=<id> index=<n>
  <clause>` and `family-region def=<id> index=<n> longer=<region>
  shorter=<region>` rows retain contract order. Parent captures and total
  lifetime slots are separate counts; ordinary parameter rows supply type and
  const parameter identities and kinds.
- `opaque <id> owner=<def> source=<file>:<node> application=<type> hidden=<type|->
  role=<trait-result|defining-result> storage-proof=pending` records each opaque
  declaration in identity order. `opaque-bound id=<id> index=<n> <clause>` keeps
  the published bound order. The application type contains exactly the selected
  edition-2024 or precise captures. A retained hidden type is private defining
  evidence, not permission for a caller to equate it with the public identity.
- `opaque-body-result def=<id> type=<type>` records the private body result,
  sorted by defining function. `opaque-implementation owner=<impl> id=<opaque>
  type=<type> parent-regions=<count> regions=[<region>,...]` records a proved
  trait-method override template, sorted by impl owner and opaque identity.
  Its ordered region map translates trait method slots into template coordinates.
- `proof <id> body=<file>:<node> source=<file>:<node> pending` introduces a
  retained proof in insertion order. Its ordered `proof-source`, `proof-scope`,
  `proof-owned`, `proof-block`, `proof-relation` and `proof-type` rows preserve
  source indices, parent scopes, universal counts, scope depths, half-open owned
  lifetime intervals, restoration blocks, equalities/outlives and type-outlives
  debts. Scope zero is the body root; nested scopes have explicit parents.
  Block `aliases` and `source` flags describe restoration, not new assumptions.
- `eof <counts>` ends the full view. Counts extend rust-trait-solving's totals in this order:
  `quantifiers`, `families`, `family-bounds`, `family-regions`, `opaques`,
  `opaque-bounds`, `hidden-types`, `opaque-body-results`, `opaque-implementations`,
  `proofs`, `proof-scopes`, `proof-blocks`, `proof-sources`, `proof-owned`,
  `proof-relations`, `proof-types`. Each counts its matching records;
  `hidden-types` counts opaque records with a non-dash hidden value.

Numbers are decimal, booleans are `true`/`false`, and list commas have no spaces.
Order the records deterministically. The `pending` marker denotes an obligation
that the complete region, loan, or storage proof must still check before LowIR.

The supplemental `--emit-lowir` lane proves complete region, ownership,
destruction and layout obligations before emitting the existing LowIR contract.
Build and run executable examples through CPPGM using the rust-procedural-lowering procedure.
Implement Rust frontend phases within your compiler. Success exits 0 with newline-terminated stdout and empty stderr. Diagnosed
rejection exits 1 with empty stdout. Panics, signals, timeouts and exit 86 are
implementation failures, never accepted negative outcomes.

## Implementation and performance

Reuse the parsed syntax, canonical type graph, binder substitution and lifetime
proof machinery. Represent quantified clauses explicitly, binding both subject
and predicate inputs. Ordinary goals must retain their existing fast path; do not
copy or rescan whole caller environments for each quantified application.

Keep universal proof, assumption instantiation and opaque reveal as distinct
operations. Scope-aware cache keys include the full environment, mode and binder
identity. Pending work retains its exact continuation and owned allocations.
Successful structural sharing never shares caller permissions. Traverse recursive
obligations iteratively with charged work and diagnosed limits; unfinished or
cycle-cutoff answers are not completed negative evidence.

When testing efficiency, vary binder depth, the number of quantified
premises, the number of independent callers, and repeated generic or
opaque applications.

### Debugging quantified proofs

Compare two uses under one binder with a use under a fresh binder. Check
which lifetimes are shared and which proof owns each relation. Try a failed
candidate before a successful one and reverse their search order. Discarded
probes must leave the selected evidence intact. When inspection differs,
start with the first changed `proof-scope` or `proof-owned` record.

This release deliberately rejects three proofs accepted by pinned rustc.
Compare the [raw environment premise](../../validation/suite/rust-generic-bounds/tests/spec/assoc-bounds/certified-premises/raw-environment-premise.rs)
with a caller-lifetime premise, the [projected supertrait key](../../validation/suite/rust-generic-bounds/tests/spec/assoc-bounds/elaborated-premises/elaborated-projection-argument.rs)
with a concrete key, and the [conditional method with its own bound](../../validation/suite/rust-generic-bounds/tests/spec/assoc-bounds/projection-conditions/cond-method-bound.rs)
with a method without that bound. Keep these limits local to the stated
proofs. Each control still needs its ordinary proof.

## Run the tests

Run the rust-generic-bounds test target from the repository root.

```sh
make validation FEATURES=rust-generic-bounds
```

[The manifest](../../validation/suite/rust-generic-bounds/tests/manifest.json) selects generic inspection and
executable LowIR cases. Pair successful cases with nearby failures to
check that the compiler enforced the intended lifetime, capture, or
conformance rule. Use the
[rust-procedural-lowering backend procedure](../rust-procedural-lowering/README.md#run-the-tests-and-an-executable)
to run executable examples.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
