//! `trait Combine<A, B>: FnMut(A, B) -> Self::Out` says nothing of a closure
//! that is to implement it: the signature it gives names the closure. What the
//! closure's own annotations say counts.

trait Combine<A, B>: FnMut(A, B) -> Self::Out {
    type Out;
}

impl<A, B, R, F: FnMut(A, B) -> R> Combine<A, B> for F {
    type Out = R;
}

trait Collect<T> {
    fn collect_all(values: Vec<T>) -> Self;
}

impl Collect<Option<usize>> for usize {
    fn collect_all(values: Vec<Option<usize>>) -> usize {
        values.into_iter().flatten().sum()
    }
}

impl Collect<bool> for String {
    fn collect_all(values: Vec<bool>) -> String {
        let signs = values
            .into_iter()
            .map(|value| if value { '+' } else { '-' });
        signs.collect()
    }
}

fn pairs<F, V>(left: &[&str], right: &[&str], mut combine: F) -> V
where
    F: for<'a> Combine<&'a str, &'a str>,
    V: for<'a> Collect<<F as Combine<&'a str, &'a str>>::Out>,
{
    let pairs = left.iter().zip(right);
    V::collect_all(pairs.map(|(a, b)| combine(a, b)).collect())
}

fn main() {
    let texts = ["one two", "three", "four five"];
    let parts = ["two", "e", "six"];

    let places: usize = pairs(&texts, &parts, |text: &str, part: &str| text.find(part));
    println!("{places}");

    let mut found = 0;
    let signs: String = pairs(&texts, &parts, |text: &str, part: &str| {
        found += usize::from(text.contains(part));
        text.ends_with(part)
    });
    println!("{signs} {found}");

    // Without annotations nothing says that it takes any lifetime.
    #[cfg(unannotated)]
    println!(
        "{}",
        pairs::<_, String>(&texts, &parts, |text, part| text == part)
    );
}
