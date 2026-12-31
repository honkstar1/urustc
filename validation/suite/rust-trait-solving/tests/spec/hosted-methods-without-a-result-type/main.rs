//! A method call passes over an inherent method whose result names an
//! associated type that the receiver does not have. A clause of the method that
//! fails is no reason to pass over it.

trait Parts {
    type Part;
    fn parts(&self) -> Vec<Self::Part>;
}

impl Parts for String {
    type Part = char;

    fn parts(&self) -> Vec<char> {
        self.chars().collect()
    }
}

trait Count {
    fn all(&self) -> usize;
    fn checked(&self) -> usize;
}

struct Pair<T>(T, T);

impl<T> Count for Pair<T> {
    fn all(&self) -> usize {
        2
    }

    fn checked(&self) -> usize {
        2
    }
}

impl<T> Pair<T> {
    fn all(&self) -> Vec<T::Part>
    where
        T: Parts,
    {
        let mut all = self.0.parts();
        all.extend(self.1.parts());
        all
    }

    fn checked(&self) -> bool
    where
        T: Parts,
    {
        self.0.parts().len() == self.1.parts().len()
    }
}

fn count<T>(pair: &Pair<T>) -> usize {
    pair.all()
}

fn main() {
    let texts = Pair(String::from("ab"), String::from("c"));
    println!("{:?} {}", texts.all(), texts.checked());

    let numbers = Pair(1, 2);
    println!("{} {}", numbers.all(), count(&texts));
    #[cfg(clause_alone)]
    println!("{}", numbers.checked());
    println!("{}", Count::checked(&numbers));
}
