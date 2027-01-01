//! A caller of `fn finder<D: Document>(..) -> impl Fn(&D, D::Key) -> usize`
//! gives `D` and so decides what `D::Key` is. The closure it gets takes that.

use std::rc::Rc;

trait Document {
    type Key;
    fn find(&self, key: Self::Key) -> Option<usize>;
}

/// A document of lines, asked for the length of one.
struct Page(Vec<&'static str>);

impl Document for Page {
    type Key = usize;
    fn find(&self, key: usize) -> Option<usize> {
        self.0.get(key).map(|line| line.len())
    }
}

/// A document of words, asked where one stands.
struct Words(String);

impl Document for Words {
    type Key = char;
    fn find(&self, key: char) -> Option<usize> {
        self.0.find(key)
    }
}

impl<T: Document> Document for Rc<T> {
    type Key = T::Key;
    fn find(&self, key: T::Key) -> Option<usize> {
        (**self).find(key)
    }
}

fn finder<D: Document>(scale: usize) -> impl Fn(&D, D::Key) -> usize {
    move |doc, key| doc.find(key).map_or(0, |at| at * scale)
}

struct Marks<D>(D);

impl<D: Document> Marks<D> {
    fn first(&self) -> impl Fn(D::Key) -> Option<usize> {
        |key| self.0.find(key)
    }
}

/// Takes the closure by a bound with the type written out.
fn sum(page: &Rc<Page>, find: impl Fn(&Rc<Page>, usize) -> usize) -> usize {
    (0..3).map(|line| find(page, line)).sum()
}

fn generic<D: Document>(doc: &D, key: D::Key) -> usize {
    #[cfg(unknown_key)]
    finder(1)(doc, 3);
    finder(100)(doc, key)
}

fn main() {
    let page = Rc::new(Page(vec!["one", "three"]));
    let find = finder(10);
    println!("{} {}", find(&page, 1), find(&page, 2));
    println!("{} {}", sum(&page, finder(1)), sum(&page, find));
    println!("{}", generic(&page, 0));

    let marks = Marks(Words("to be or not".to_string()));
    #[cfg(other_key)]
    marks.first()(3);
    println!("{:?} {:?}", marks.first()('b'), marks.first()('z'));
}
