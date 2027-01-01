//! A struct need not repeat `T: 'a` if a field's type asks for it. Two such
//! types are an associated type `F::Step` of a trait `Plan<'a, T: 'a>` and an
//! object `dyn Plan<'a, T>`. Users of the struct may then rely on `T: 'a`.

trait Plan<'a, T: 'a> {
    type Step: Copy;
    fn first(&self, all: &'a [T]) -> Self::Step;
    fn apply(&self, step: Self::Step, all: &'a [T]) -> Option<(&'a T, Self::Step)>;
}

/// `Option<F::Step>` names `F` as a `Plan<'a, T>`, which asks for `T: 'a`.
struct Walk<'a, F: Plan<'a, T>, T> {
    plan: F,
    all: &'a [String],
    step: Option<F::Step>,
    seen: Vec<T>,
}

/// So does the object.
struct Shared<'a, T> {
    plan: Box<dyn Plan<'a, T, Step = usize>>,
    last: Option<T>,
}

/// Two structs that contain each other get the clauses of both.
struct Tree<'a, T>(Vec<Branch<'a, T>>);

struct Branch<'a, T>(Tree<'a, T>, Option<Shared<'a, T>>);

/// `&'b u8` is a `T`, so `'b: 'a` is known here without being written.
fn last_of<'a, 'b>(shared: &Shared<'a, &'b u8>, other: &'b u8) -> &'a u8 {
    shared.last.unwrap_or(other)
}

fn widest<'a, 'b>(tree: &Tree<'a, &'b u8>, other: &'b u8) -> &'a u8 {
    let Tree(branches) = tree;
    let mut found = other;
    for Branch(tree, _) in branches {
        found = found.max(widest(tree, other));
    }
    found
}

struct Each(usize);

impl<'a, T: 'a> Plan<'a, T> for Each {
    type Step = usize;
    fn first(&self, _all: &'a [T]) -> usize {
        0
    }
    fn apply(&self, step: usize, all: &'a [T]) -> Option<(&'a T, usize)> {
        Some((all.get(step)?, step + self.0))
    }
}

impl<'a, F: Plan<'a, String>> Walk<'a, F, String> {
    fn run(mut self) -> Vec<String> {
        let mut step = match self.step {
            Some(step) => step,
            None => self.plan.first(self.all),
        };
        while let Some((item, next)) = self.plan.apply(step, self.all) {
            self.seen.push(item.clone());
            step = next;
        }
        self.seen
    }
}

/// `T: 'static` is not inferred from a field: it has to be written.
#[cfg(no_static)]
mod no_static {
    pub trait Keep<T: 'static> {
        type Kept;
    }
    pub struct Store<F: Keep<T>, T>(pub Option<F::Kept>, pub Option<T>);
}

/// Nothing says here that `'b` outlives `'a`.
#[cfg(unmet)]
fn unmet<'a, 'b>(_first: &'a u8, _second: &'b u8) -> usize {
    let none: Option<Shared<'a, &'b u8>> = None;
    none.iter().count()
}

fn main() {
    let all = ["a", "b", "c", "d", "e"].map(String::from);
    for (plan, step) in [(Each(2), None), (Each(1), Some(3))] {
        let walk = Walk {
            plan,
            all: &all,
            step,
            seen: Vec::new(),
        };
        println!("{:?}", walk.run());
    }
    let (near, far) = (3, 5);
    let shared = Shared {
        plan: Box::new(Each(1)),
        last: None,
    };
    println!("{}", last_of(&shared, &far));
    let found = shared.plan.apply(1, &[&7, &8]);
    println!("{found:?}");
    let tree = Tree(vec![Branch(
        Tree(Vec::new()),
        Some(Shared {
            last: Some(&near),
            ..shared
        }),
    )]);
    println!("{}", widest(&tree, &far));
}
