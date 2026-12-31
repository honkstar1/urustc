//! In `fn sum(n: u32) -> impl Fn(u32) -> u32`, a call of `sum` has a type that
//! the body has yet to decide. The bounds of the `impl` say what it can do.

fn sum(n: u32) -> impl Fn(u32) -> u32 {
    let before = if n > 0 { sum(n - 1)(n) } else { 0 };
    move |more| before + more
}

/// Called through a variable, a reference and a box.
fn latest<T: Clone + Default + 'static>(depth: u32) -> impl Fn(T) -> T {
    let mut last = T::default();
    if depth > 0 {
        let call = latest(depth - 1);
        let borrowed = &call;
        last = borrowed(last);
        let boxed = Box::new(latest::<T>(0));
        last = boxed(last);
    }
    move |given| [&last, &given][1].clone()
}

trait Parser<I> {
    type Output;
    fn parse(&self, input: I) -> Option<(I, Self::Output)>;
}

/// The closure's result decides the `Output` of this impl.
struct Read<F>(F);

impl<I, T, F: Fn(I) -> Option<(I, T)>> Parser<I> for Read<F> {
    type Output = T;
    fn parse(&self, input: I) -> Option<(I, T)> {
        (self.0)(input)
    }
}

fn output<I, P: Parser<I>>(parser: P, input: I) -> Option<P::Output> {
    parser.parse(input).map(|(_, output)| output)
}

/// The type of the output is known from the bound, so it has methods.
fn skip<'a>(count: usize) -> impl Parser<&'a str, Output = String> {
    let marks = match count {
        0 => String::new(),
        _ => output(skip(count - 1), "text").map_or(String::new(), |rest| rest.to_uppercase()),
    };
    Read(move |input: &'a str| {
        let rest = input.get(count..);
        rest.map(|rest| (rest, format!("{rest}{marks}")))
    })
}

/// Generic over the input, which the call leaves open.
fn constant<I>(depth: u32) -> impl Parser<I, Output = u32>
where
    I: Default,
{
    let value = match depth {
        0 => 1,
        _ => output::<I, _>(constant(depth - 1), I::default()).map_or(0, |value| value * 2 + 1),
    };
    Read(move |input| Some((input, value)))
}

/// An iterator over all but the first, and one without items.
fn walk<T: Copy>(items: &[T]) -> impl Iterator<Item = T> {
    let mut all = Vec::new();
    if let [first, rest @ ..] = items {
        for item in walk(rest) {
            all.push(item);
        }
        all.push(*first);
        all.extend(walk(&[]).enumerate().map(|(_, item): (usize, T)| item));
    }
    all.into_iter()
}

// A result of the call is a `u32` within the function too.
#[cfg(output)]
fn denied(n: u32) -> impl Fn(u32) -> u32 {
    let before: u64 = if n > 0 { denied(n - 1)(n) } else { 0 };
    move |more| before as u32 + more
}

// What the `impl` does not promise is not known, even here.
#[cfg(promised)]
fn denied(n: u32) -> impl Copy {
    if n > 0 {
        denied(n - 1)(n);
    }
    |more: u32| more
}

fn main() {
    println!("{} {}", sum(0)(5), sum(4)(5));
    println!("{}", latest::<String>(2)(String::from("given")));
    println!("{:?} {:?}", output(skip(2), "427"), output(skip(2), "x"));
    println!("{:?}", output(constant(3), 'i'));
    println!("{:?}", walk(&[1, 2, 3]).collect::<Vec<_>>());
}
