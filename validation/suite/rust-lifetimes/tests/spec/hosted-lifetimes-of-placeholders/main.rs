//! In `let found: Vec<_> = ..`, the `_` may become a `&'a Name<'e>`. Each of
//! the two lifetimes is found by itself, although the annotation writes none.

#[derive(Debug)]
struct Name<'e>(&'e str);

struct Names<'e> {
    all: Vec<Name<'e>>,
    order: [usize; 2],
}

impl<'e> Names<'e> {
    /// `'a` is the borrow of `self`, which can be much shorter than `'e`.
    fn long<'a>(&'a self) -> Vec<&'a Name<'e>> {
        let mut found: Vec<_> = Vec::new();
        for name in &self.all {
            if name.0.len() > 2 {
                found.push(name);
            }
        }
        found
    }

    fn first<'a>(&'a self) -> Option<&'a Name<'e>> {
        let first: Option<_> = self.all.iter().next();
        first
    }

    fn ordered<'a>(&'a self) -> [(usize, &'a Name<'e>); 2] {
        let [a, b] = self.order;
        let pairs: [(_, _); 2] = [(a, &self.all[a]), (b, &self.all[b])];
        pairs
    }
}

/// The text of a name lives on when the list of names is gone.
fn longest<'e>(all: Vec<Name<'e>>) -> &'e str {
    let names = Names { all, order: [0, 0] };
    let mut longest = "";
    for Name(text) in names.long() {
        if text.len() > longest.len() {
            longest = text;
        }
    }
    longest
}

/// What is found is borrowed from `names`.
#[cfg(borrow_of_local)]
fn wrong<'e>(all: Vec<Name<'e>>) -> Option<&'e Name<'e>> {
    let names = Names { all, order: [0, 0] };
    let first: Option<_> = names.all.iter().next();
    first
}

/// A lifetime that is written is not open.
#[cfg(annotated_static)]
fn wrong<'a, 'e>(names: &'a Names<'e>) -> Option<&'a Name<'e>> {
    let first: Option<&'static _> = names.all.iter().next();
    first
}

fn main() {
    let text = String::from("one three");
    let (one, three) = text.split_at(3);
    let names = Names {
        all: vec![Name("no"), Name(one), Name(three)],
        order: [2, 0],
    };
    println!("{:?}", names.long());
    println!("{:?} {:?}", names.first(), names.ordered());
    println!("{}", longest(names.all));
}
