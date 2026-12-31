//! A path such as `Self::Out::Parts` names a type before its member. The
//! member has that type's lifetimes, and the lifetimes of the trait in
//! `<T as Open<'i>>::File::read` belong to the type and not to `read`.

enum Split<'t> {
    Parts(&'t str, &'t str),
    Whole(&'t str),
}

impl<'t> Split<'t> {
    fn whole(text: &'t str) -> Self {
        Split::Whole(text)
    }
}

trait Parse {
    type Out;
    type Name;
    fn parse(self) -> Self::Out;
    fn name(out: Self::Out) -> Self::Name;
}

/// The outer borrow is shorter than the text.
struct Field<'r, 't>(&'r &'t str);

impl<'r, 't> Parse for Field<'r, 't> {
    #[cfg(not(short_member))]
    type Out = Split<'t>;
    #[cfg(short_member)]
    type Out = Split<'r>;
    type Name = &'t str;
    fn parse(self) -> Split<'t> {
        match self.0.split_once('=') {
            Some((name, value)) => Self::Out::Parts(name, value),
            None if self.0.is_empty() => <Self as Parse>::Out::Whole("nothing"),
            None => Self::Out::whole(self.0),
        }
    }
    fn name(out: Split<'t>) -> &'t str {
        let (Self::Out::Parts(name, _) | Self::Out::Whole(name)) = out;
        name
    }
}

fn split(text: &str) -> Split<'_> {
    let field = text;
    Field(&field).parse()
}

fn name_of(text: &str) -> &str {
    Field::name(split(text))
}

// The trait before the member has a lifetime of its own.

trait Read {
    fn read<'x>(text: &'x str) -> &'x str;
}

trait Open<'i> {
    type File: Read;
}

struct First;

impl Read for First {
    fn read<'x>(text: &'x str) -> &'x str {
        &text[..1]
    }
}

impl<'i> Open<'i> for &'i str {
    type File = First;
}

fn open<'i, 'x, T: Open<'i>>(_: T, text: &'x str) -> &'x str {
    let read = <T as Open<'i>>::File::read;
    read(<T as Open<'i>>::File::read(text))
}

// A function's clause about a projection is proved for what it is.

trait Body {
    type Data;
    fn data(self) -> Self::Data;
}

struct Counted<B>(B);

impl<B: Body> Body for Counted<B> {
    type Data = B::Data;
    fn data(self) -> B::Data {
        self.0.data()
    }
}

impl Body for u8 {
    type Data = String;
    fn data(self) -> String {
        format!("data {self}")
    }
}

fn keep<B: Body>(body: B) -> Box<dyn std::any::Any>
where
    B::Data: 'static,
{
    Box::new(body.data())
}

fn keep_counted<B: Body>(body: B) -> Box<dyn std::any::Any>
where
    B::Data: 'static,
{
    keep(Counted(body))
}

#[cfg(unproved)]
fn wrong<B: Body>(body: B) -> Box<dyn std::any::Any> {
    keep(Counted(body))
}

fn main() {
    for text in ["name=value", "word", ""] {
        match split(text) {
            Split::Parts(name, value) => println!("{name} is {value}, {}", name_of(text)),
            Split::Whole(text) => println!("{text}"),
        }
    }
    println!("{}", open("file", "text"));
    println!("{:?}", keep_counted(7u8).downcast::<String>());
}
