//! The recursion limit is on how deep a projection stands within the results
//! that led to it. How many of them a type needs in all is another matter.
use std::marker::PhantomData;

/// Binary numbers, the last digit outermost: `N<N<N<End, I>, O>, I>` is 5.
struct End;
struct O;
struct I;
struct N<Rest, Digit>(PhantomData<(Rest, Digit)>);

trait Number {
    const VALUE: u64;
}
impl Number for End {
    const VALUE: u64 = 0;
}
impl<U: Number> Number for N<U, O> {
    const VALUE: u64 = 2 * U::VALUE;
}
impl<U: Number> Number for N<U, I> {
    const VALUE: u64 = 2 * U::VALUE + 1;
}

trait Before {
    type Output;
}
impl Before for N<End, I> {
    type Output = End;
}
impl<U, B> Before for N<N<U, B>, I> {
    type Output = N<N<U, B>, O>;
}
impl<U: Before> Before for N<U, O> {
    type Output = N<U::Output, I>;
}

/// A shift appends a zero, and shifts the result by the number before. So it
/// has as many levels as the number is large.
trait Shift<By> {
    type Output;
}
impl<U> Shift<End> for U {
    type Output = U;
}
impl<U, V, B> Shift<N<V, B>> for U
where
    N<V, B>: Before,
    N<U, O>: Shift<<N<V, B> as Before>::Output>,
{
    type Output = <N<U, O> as Shift<<N<V, B> as Before>::Output>>::Output;
}
type Shifted<A, By> = <A as Shift<By>>::Output;

type N3 = N<N<End, I>, I>;
type N19 = N<N<N<N<N<End, I>, O>, O>, I>, I>;
type N31 = N<N<N<N<N<End, I>, I>, I>, I>, I>;

/// Five shifts take more than 128 steps together, but none is 128 levels deep.
struct Table<A>(PhantomData<A>);
type Row = (
    Shifted<N3, N19>,
    Shifted<N3, N31>,
    Shifted<N19, N31>,
    Shifted<N31, N31>,
    Shifted<N31, N19>,
);
impl Table<N3> {
    fn row(&self) -> PhantomData<Row> {
        PhantomData
    }
}

#[cfg(levels)]
type N251 = N<N<N<N31, O>, I>, I>;
#[cfg(levels)]
impl Table<N31> {
    fn row(&self) -> PhantomData<Shifted<N3, N251>> {
        PhantomData
    }
}

fn values<A: Number, B: Number, C: Number, D: Number, E: Number>(
    _: PhantomData<(A, B, C, D, E)>,
) -> [u64; 5] {
    [A::VALUE, B::VALUE, C::VALUE, D::VALUE, E::VALUE]
}

fn main() {
    println!("{:?}", values(Table::<N3>(PhantomData).row()));
}
