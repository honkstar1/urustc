//! The definition of an associated type assumes the lifetime bounds of its
//! impl: `N: 'static` there meets the `where Self: 'a` of `N::Line<'a>`.

/// Something that can be shown as a line borrowed from it.
trait Show {
    type Line<'a>
    where
        Self: 'a;
    fn line(&self) -> Self::Line<'_>;
}

impl Show for String {
    type Line<'a> = &'a str;
    fn line(&self) -> &str {
        self.trim()
    }
}

/// What a rule makes of a node of type `N`.
trait Rule<N> {
    type Output<'a>
    where
        N: 'a;
    fn apply<'a>(&self, node: &'a N) -> Self::Output<'a>;
}

struct Plain;

impl<N: Show + 'static> Rule<N> for Plain {
    type Output<'a> = N::Line<'a>;
    fn apply<'a>(&self, node: &'a N) -> N::Line<'a> {
        node.line()
    }
}

struct Repeated(usize);

impl<N> Rule<N> for Repeated
where
    N: Show + 'static,
{
    type Output<'a> = Vec<<N as Show>::Line<'a>>;
    fn apply<'a>(&self, node: &'a N) -> Self::Output<'a> {
        (0..self.0).map(|_| node.line()).collect()
    }
}

/// The clause may also stand at the definition.
struct Pair;

impl<N: Show> Rule<N> for Pair {
    type Output<'a>
        = (N::Line<'a>, N::Line<'a>)
    where
        N: 'a;
    fn apply<'a>(&self, node: &'a N) -> Self::Output<'a> {
        (node.line(), node.line())
    }
}

/// Nothing says that `N` outlives `'a`.
#[cfg(unbounded)]
mod unbounded {
    use super::{Rule, Show};

    pub struct Short;

    impl<N: Show> Rule<N> for Short {
        type Output<'a> = N::Line<'a>;
        fn apply<'a>(&self, node: &'a N) -> Self::Output<'a> {
            node.line()
        }
    }
}

fn main() {
    let node = " leaf ".to_string();
    println!("[{}]", Plain.apply(&node));
    println!("{:?}", Repeated(2).apply(&node));
    println!("{:?}", Pair.apply(&node));
}
