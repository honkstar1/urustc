//! `type Page<'b>: for<'a> Opens<'a, Text = Self::Text<'a>>` says what a page
//! gives when it is opened for `'a`: a text of `'a`. It borrows from the page,
//! so it may not outlive the page, and the page stays borrowed.

trait Opens<'a, Bound = &'a Self> {
    type Text;
    fn open(&'a mut self) -> Self::Text;
}

trait Book {
    type Text<'a>: AsRef<str> + Copy;
    type Page<'b>: for<'a> Opens<'a, Text = Self::Text<'a>>
    where
        Self: 'b;
    fn page(&self, at: usize) -> Self::Page<'_>;
}

struct Poems(Vec<&'static str>);

struct Copied {
    text: String,
    opened: usize,
}

impl<'a> Opens<'a> for Copied {
    type Text = &'a str;

    fn open(&'a mut self) -> &'a str {
        self.opened += 1;
        &self.text[..self.opened.min(self.text.len())]
    }
}

impl Book for Poems {
    type Text<'a> = &'a str;
    type Page<'b> = Copied;

    fn page(&self, at: usize) -> Copied {
        Copied {
            text: self.0[at].repeat(3),
            opened: 0,
        }
    }
}

#[cfg(outlives_the_page)]
fn first<'b, B: Book>(book: &'b B) -> B::Text<'b> {
    let mut page = book.page(0);
    page.open()
}

#[cfg(opened_twice)]
fn twice<B: Book>(book: &B) -> bool {
    let mut page = book.page(0);
    let first = page.open();
    let second = page.open();
    first.as_ref() == second.as_ref()
}

#[cfg(page_moved)]
fn moved<B: Book>(book: &B) -> usize {
    let mut page = book.page(0);
    let text = page.open();
    drop(page);
    text.as_ref().len()
}

fn lengths<B: Book>(book: &B, at: usize) -> [usize; 3] {
    let mut page = book.page(at);
    let first = page.open().as_ref().len();
    let text = page.open();
    let second = text.as_ref().len();
    let third = page.open().as_ref().len();
    [first, second, third]
}

fn main() {
    let book = Poems(vec!["o rose ", "x", ""]);
    #[cfg(outlives_the_page)]
    println!("{}", first(&book));
    #[cfg(opened_twice)]
    println!("{}", twice(&book));
    #[cfg(page_moved)]
    println!("{}", moved(&book));
    for at in 0..3 {
        println!("{:?}", lengths(&book, at));
    }
}
