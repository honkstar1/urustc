//! The signature of a closure can come from a bound that only derives from
//! `Fn`, with a result that is still open. And its parameter can be an
//! associated type at the bound's own lifetime, one type in the whole body.

trait Key<T, K>: Fn(&T) -> K {}

impl<T, K, F: Fn(&T) -> K> Key<T, K> for F {}

struct Point {
    x: i32,
    y: i32,
}

/// `K` is what the closure returns.
fn sorted<T, K: Ord, L: Ord>(
    mut list: Vec<T>,
    first: impl Key<T, K>,
    second: impl Key<T, L>,
) -> Vec<T> {
    list.sort_by(|a, b| first(a).cmp(&first(b)).then(second(a).cmp(&second(b))));
    list
}

trait Node: Copy {
    type Child<'c>: Node;

    /// Calls `visit` with each child.
    fn children(self, visit: impl for<'c> FnMut(Self::Child<'c>));
    fn same(self, other: Self) -> bool;
}

#[derive(Clone, Copy)]
struct Letters<'t>(&'t str);

impl<'t> Node for Letters<'t> {
    type Child<'c> = Letters<'t>;

    fn children(self, mut visit: impl for<'c> FnMut(Letters<'t>)) {
        for at in 0..self.0.len() {
            visit(Letters(&self.0[at..=at]));
        }
    }

    fn same(self, other: Self) -> bool {
        self.0.eq_ignore_ascii_case(other.0)
    }
}

fn pair<T: Copy>(value: T) -> Option<(T, T)> {
    Some((value, value))
}

/// Inside the closure, `child` and what `pair` makes of it have one type.
fn equal_children<N: Node>(node: N) -> usize {
    let mut count = 0;
    node.children(|child| {
        if pair(child).is_some_and(|(a, b)| child.same(a) && a.same(b)) {
            count += 1;
        }
    });
    count
}

#[cfg(two_lifetimes)]
fn neighbors<N: Node>(node: N) -> usize {
    let (mut last, mut count) = (None, 0);
    node.children(|child| {
        if last.is_some_and(|last| child.same(last)) {
            count += 1;
        }
        last = Some(child);
    });
    count
}

fn main() {
    let points = [(2, 1), (1, 7), (1, -3)].map(|(x, y)| Point { x, y });
    for point in sorted(points.into(), |p| p.x, |p| i64::from(p.y)) {
        println!("{} {}", point.x, point.y);
    }
    println!("{}", equal_children(Letters("aAbc")));
    #[cfg(two_lifetimes)]
    println!("{}", neighbors(Letters("aAbc")));
}
