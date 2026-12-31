//! `trait Rows<S: Source>: Iterator<Item = S::Row>` says what a `dyn Rows<S>`
//! gives by an associated type. With `S = Text<'t>` that is a `&'t str`.

trait Source {
    type Row;
}

struct Text<'t>(&'t str);

impl<'t> Source for Text<'t> {
    type Row = &'t str;
}

trait Rows<S: Source>: Iterator<Item = S::Row> {
    fn source(&self) -> &S;
}

struct Split<'t>(Text<'t>, std::str::Split<'t, char>);

impl<'t> Iterator for Split<'t> {
    type Item = &'t str;
    fn next(&mut self) -> Option<&'t str> {
        self.1.next()
    }
}

impl<'t> Rows<Text<'t>> for Split<'t> {
    fn source(&self) -> &Text<'t> {
        &self.0
    }
}

/// The row may stand in an argument of the supertrait as well.
trait First<T> {
    fn first(&self) -> T;
}

trait Head<S: Source>: First<S::Row> {}

impl<'t> First<&'t str> for Text<'t> {
    fn first(&self) -> &'t str {
        &self.0[..1]
    }
}

impl<'t> Head<Text<'t>> for Text<'t> {}

/// The caller's source isn't known here, and its lifetime neither.
fn object<'r, S: Source + 'r>(rows: &'r mut (impl Rows<S> + 'r)) -> &'r mut (dyn Rows<S> + 'r) {
    rows
}

fn head_object<'r, S: Source>(head: &'r (impl Head<S> + 'r)) -> &'r (dyn Head<S> + 'r) {
    head
}

fn second<'t>(rows: &mut dyn Rows<Text<'t>>) -> Option<&'t str> {
    rows.next();
    rows.next()
}

/// An object of the supertrait has the same lifetime in its `Item`.
fn upcast<'r, 't>(
    rows: &'r mut (dyn Rows<Text<'t>> + 'r),
) -> &'r mut (dyn Iterator<Item = &'t str> + 'r) {
    rows
}

fn head<'t>(text: &dyn Head<Text<'t>>) -> &'t str {
    text.first()
}

#[cfg(equality)]
fn freed(text: String) -> Option<&'static str> {
    fn keep<'t>(rows: &mut dyn Rows<Text<'t>>) -> Option<&'static str> {
        rows.next()
    }
    keep(object(&mut Split(Text(&text), text.split(' '))))
}

#[cfg(argument)]
fn freed(text: String) -> Option<&'static str> {
    fn keep<'t>(text: &dyn Head<Text<'t>>) -> &'static str {
        text.first()
    }
    Some(keep(head_object(&Text(&text))))
}

#[cfg(object)]
fn freed(text: String) -> Option<&'static str> {
    fn keep<'r, 't>(
        rows: &'r mut (dyn Rows<Text<'t>> + 'r),
    ) -> &'r mut (dyn Iterator<Item = &'static str> + 'r) {
        rows
    }
    keep(object(&mut Split(Text(&text), text.split(' ')))).next()
}

fn main() {
    let text = String::from("one two three");
    let mut rows = Split(Text(&text), text.split(' '));
    println!("{:?} of {:?}", second(object(&mut rows)), rows.source().0);
    println!(
        "{:?}",
        upcast(object(&mut rows)).map(str::len).sum::<usize>()
    );
    println!("{}", head(head_object(&Text(&text))));
    #[cfg(any(equality, argument, object))]
    println!("{:?}", freed("freed text".to_string()));
}
