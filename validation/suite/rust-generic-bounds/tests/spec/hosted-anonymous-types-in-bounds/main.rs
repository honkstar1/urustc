//! `I: IntoIterator<Item = impl Debug>` in a list of generic parameters adds
//! a parameter without a name, as `impl Debug` in an argument's type does.
//! Functions and impls can have such bounds.

use std::fmt::Debug;
use std::hash::{DefaultHasher, Hash, Hasher};

fn shown<I: IntoIterator<Item = impl Debug>>(items: I) -> Vec<String> {
    let mut all = Vec::new();
    for item in items {
        all.push(format!("{item:?}"));
    }
    all
}

/// It comes after the parameters that are written, and one in an argument
/// comes after it.
fn converted<T: Debug, I: IntoIterator<Item = impl Into<T>>>(
    items: I,
    last: impl Into<T>,
) -> String {
    let mut all: Vec<T> = items.into_iter().map(Into::into).collect();
    all.push(last.into());
    format!("{all:?}")
}

/// One inside another.
struct Filter(u64);

impl Filter {
    fn with<'a, H: Hash + 'a, I: IntoIterator<IntoIter = impl ExactSizeIterator<Item = &'a H>>>(
        self,
        items: I,
    ) -> usize {
        let items = items.into_iter();
        let count = items.len();
        let mut hasher = DefaultHasher::new();
        for item in items {
            item.hash(&mut hasher);
        }
        count + usize::from(hasher.finish() == self.0)
    }
}

struct Total(u32);

impl<I: Iterator<Item = impl Into<u32>>> From<I> for Total {
    fn from(items: I) -> Self {
        Total(items.map(Into::into).sum())
    }
}

trait Count {
    fn count<I: IntoIterator<Item = impl Debug>>(&self, items: I) -> usize;
}

impl Count for u8 {
    fn count<I: IntoIterator<Item = impl Debug>>(&self, items: I) -> usize {
        shown(items).len() + usize::from(*self)
    }
}

#[cfg(in_a_clause)]
fn wrong<I>(items: I)
where
    I: IntoIterator<Item = impl Debug>,
{
}

#[cfg(of_a_struct)]
struct Wrong<I: Iterator<Item = impl Debug>>(I);

fn main() {
    println!("{:?} {:?}", shown([1, 2]), shown::<Vec<char>>(vec!['a']));
    println!("{}", converted::<u32, _>([1_u8, 2], 'a'));
    println!("{}", Filter(0).with(&[1, 2, 3]));
    println!(
        "{} {}",
        Total::from([1_u16, 2].into_iter()).0,
        1.count("ab".chars())
    );

    // A caller cannot name it.
    #[cfg(too_many_arguments)]
    println!("{:?}", shown::<Vec<char>, char>(vec!['a']));
}
