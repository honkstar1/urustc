//! `&&[T; N]` dereferences to an expected `&[T; N]` also where `N` is a
//! parameter: the two lengths are the same one.

struct Show<T>(T);

impl<'a, const N: usize> Show<&'a [&'a str; N]> {
    fn text(self) -> String {
        format!("{}: {}", N, self.0.concat())
    }
}

impl<'a, const N: usize> Show<&'a Option<&'a [&'a str; N]>> {
    fn text(self) -> String {
        match self.0 {
            Some(parts) => Show::<&[&'a str; N]>(parts).text(),
            None => format!("{N}: nothing"),
        }
    }
}

fn first<'a, const N: usize>(rows: &'a &'a [[&'a str; N]; 2]) -> Show<&'a [[&'a str; N]; 2]> {
    Show::<&[[&'a str; N]; 2]>(rows)
}

#[cfg(other_length)]
fn wrong<'a, const N: usize, const M: usize>(rows: &'a &'a [u8; N]) -> Show<&'a [u8; M]> {
    Show::<&[u8; M]>(rows)
}

fn main() {
    println!("{}", Show(&Some(&["a", "b", "c"])).text());
    println!("{}", Show(&None::<&[&str; 4]>).text());
    println!("{}", first(&&[["d", "e"], ["f", "g"]]).0[1][0]);
}
