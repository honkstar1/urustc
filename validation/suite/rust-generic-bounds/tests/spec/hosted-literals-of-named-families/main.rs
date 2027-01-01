//! A literal or a pattern that names its struct by an associated type of
//! `Self` has the lifetimes of that type, not those of `Self`.

trait Engine {
    /// The engine that reads another address.
    type Of<'a>;
    /// One that borrows nothing.
    type Fixed;

    fn open(address: &str) -> Self::Of<'_>;
    fn fixed() -> Self::Fixed;
}

#[derive(Debug)]
struct Local<'a> {
    address: &'a str,
    path: &'a str,
}

impl<'a> Engine for Local<'a> {
    type Of<'b> = Local<'b>;
    type Fixed = Local<'static>;

    fn open(address: &str) -> Self::Of<'_> {
        // One that borrows a local value.
        let scheme = address[..4].to_uppercase();
        let first = Self::Of {
            address: &scheme,
            path: &scheme,
        };
        let length = first.address.len() + first.path.len();

        // One that borrows what the caller gave.
        let Self::Of { address, path } = Self::Of {
            address,
            path: &address[length..],
        };
        #[cfg(short_family)]
        let path = &*scheme;
        Self::Of { address, path }
    }

    fn fixed() -> Local<'static> {
        let path = "p";
        #[cfg(short_static)]
        let path = String::from(path);
        #[cfg(short_static)]
        let path = &*path;
        Self::Fixed { address: "a", path }
    }
}

/// `Self` is the impl's own type, with its lifetime.
impl<'a> Local<'a> {
    fn joined(&self, path: &'a str) -> Self {
        #[cfg(short_self)]
        let path = path.to_uppercase();
        #[cfg(short_self)]
        let path = &*path;
        Self { path, ..*self }
    }
}

/// The lifetimes in the type's arguments count as well.
struct Pair<'a, T> {
    first: &'a str,
    second: T,
}

trait Measure<'a> {
    type Parts;
    fn measure(first: &'a str, second: &str) -> usize;
}

impl<'a> Measure<'a> for Pair<'a, &'a str> {
    type Parts = Pair<'a, Option<&'a str>>;

    fn measure(first: &'a str, second: &str) -> usize {
        let parts = Self::Parts {
            first,
            #[cfg(not(short_part))]
            second: Some(first),
            #[cfg(short_part)]
            second: Some(second),
        };
        let pair = Self {
            first,
            #[cfg(not(short_argument))]
            second: first,
            #[cfg(short_argument)]
            second,
        };
        let length = parts.second.map_or(0, str::len) + parts.first.len();
        length * pair.second.len() + second.len() - pair.first.len()
    }
}

fn main() {
    let text = String::from("http://a/b");
    let local = Local::open(&text);
    println!("{local:?} {:?}", Local::fixed());
    println!("{:?}", local.joined("/c"));
    println!("{}", Pair::measure("four", &text));
}
