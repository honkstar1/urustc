//! An associated type may be declared with a bound, and a function may have
//! a clause on it that differs in lifetimes alone. The clause comes first:
//! `<L::Reader as Read<&'b str>>::Out` is no ambiguity.

trait Read<R> {
    type Out;
    fn read(&self, from: R) -> Self::Out;
}

trait Library<R> {
    type Reader: Read<R>;
    fn reader(&self) -> Self::Reader;
}

/// `Reader: Read<&'a str>` is declared, `Reader: Read<&'b str>` is not.
fn read_both<'a, 'b, L: Library<&'a str>>(
    library: &L,
    given: <L::Reader as Read<&'b str>>::Out,
    local: &'b str,
) -> [<L::Reader as Read<&'b str>>::Out; 2]
where
    L::Reader: Read<&'b str>,
{
    [given, library.reader().read(local)]
}

/// The clause may also say what `Out` is.
fn longer<'a, 'b, L: Library<&'a str>>(
    library: &L,
    given: <L::Reader as Read<&'b str>>::Out,
    local: &'b str,
) -> usize
where
    L::Reader: Read<&'b str, Out = usize>,
{
    given.max(library.reader().read(local))
}

/// And in an impl.
trait Result {
    type Of;
}

impl<'a, 'b, L: Library<&'a str>> Result for (L, &'a str, &'b str)
where
    L::Reader: Read<&'b str>,
{
    type Of = <L::Reader as Read<&'b str>>::Out;
}

struct Lengths;

impl<'a> Library<&'a str> for Lengths {
    type Reader = Lengths;
    fn reader(&self) -> Lengths {
        Lengths
    }
}

impl<'a> Read<&'a str> for Lengths {
    type Out = usize;
    fn read(&self, from: &'a str) -> usize {
        from.len()
    }
}

// With the clause, the declared bound says nothing of `Out` any more.
#[cfg(declared)]
fn denied<'a, 'b, L: Library<&'a str>>(_: L, _: <L::Reader as Read<&'a str>>::Out)
where
    L::Reader: Read<&'b str>,
{
}

// Two clauses stand beside each other.
#[cfg(two_clauses)]
fn denied<'a, 'b, R: Read<&'a str> + Read<&'b str>>(_: R, _: <R as Read<&'b str>>::Out) {}

fn main() {
    let local = String::from("local");
    println!("{:?}", read_both(&Lengths, 3, &local));
    println!("{}", longer(&Lengths, 3, &local));
    let of: <(Lengths, &str, &str) as Result>::Of = 7;
    println!("{of}");
}
