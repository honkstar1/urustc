//! Whether a syntax tree or a deep chain of types is `Send` and `Sync` takes
//! one look at each type, however often and from wherever the others name it.

use std::sync::Arc;

/// Every implementation proves `Send` and `Sync` of its type again.
trait Part: Send + Sync {
    const NAME: &'static str;
}

/// The nodes of a tree, each of which holds all the others.
macro_rules! nodes {
    ($($node:ident)*) => {
        $(
            #[derive(Default)]
            struct $node {
                parts: Vec<Node>,
                next: Option<Box<Node>>,
            }
            impl Part for $node {
                const NAME: &'static str = stringify!($node);
            }
        )*
        enum Node {
            $($node(Box<$node>),)*
        }
        impl Node {
            fn size(&self) -> usize {
                match self {
                    $(Node::$node(node) => {
                        1 + node.parts.iter().chain(node.next.as_deref()).map(Node::size).sum::<usize>()
                    })*
                }
            }
        }
        fn forest() -> Vec<Node> {
            vec![$(Node::$node(Box::default())),*]
        }
        const NAMES: &[&str] = &[$($node::NAME),*];
    };
}

nodes! {
    A0 A1 A2 A3 A4 A5 A6 A7 B0 B1 B2 B3 B4 B5 B6 B7 C0 C1 C2 C3 C4 C5 C6 C7
    D0 D1 D2 D3 D4 D5 D6 D7 E0 E1 E2 E3 E4 E5 E6 E7 F0 F1 F2 F3 F4 F5 F6 F7
    G0 G1 G2 G3 G4 G5 G6 G7 H0 H1 H2 H3 H4 H5 H6 H7 I0 I1 I2 I3 I4 I5 I6 I7
    J0 J1 J2 J3 J4 J5 J6 J7
}

/// Each level holds the next one twice, and `Arc` asks two traits of it.
macro_rules! levels {
    ($last:ident) => {
        #[derive(Default)]
        struct $last(End);
        impl $last {
            fn depth(&self) -> usize {
                size_of_val(&self.0)
            }
        }
    };
    ($level:ident $next:ident $($rest:ident)*) => {
        #[derive(Default)]
        struct $level(Arc<$next>, Option<Arc<$next>>);
        impl $level {
            fn depth(&self) -> usize {
                1 + self.1.as_ref().unwrap_or(&self.0).depth()
            }
        }
        levels! { $next $($rest)* }
    };
}

levels! {
    L0 L1 L2 L3 L4 L5 L6 L7 L8 L9 M0 M1 M2 M3 M4 M5 M6 M7 M8 M9
    N0 N1 N2 N3 N4 N5 N6 N7 N8 N9 O0 O1 O2 O3 O4 O5 O6 O7 O8 O9
}

#[cfg(not(shared_cell))]
type End = u8;
#[cfg(shared_cell)]
type End = std::cell::Cell<u8>;

struct Shared<T: Send + Sync>(T);

/// A clause without parameters holds in the whole signature.
fn first(shared: Shared<L0>) -> usize
where
    Vec<u8>: Clone,
{
    shared.0.depth()
}

fn check<T: Send + Sync>(value: T) -> T {
    value
}

fn main() {
    let tree = check(A0 {
        parts: forest(),
        next: forest().pop().map(Box::new),
    });
    println!("{} {}", Node::A0(Box::new(tree)).size(), NAMES[9]);
    println!("{} {}", first(Shared(L0::default())), NAMES.concat().len());
}
