//! A method's clause `Self::Span: 'b` may come down to a projection that
//! names a lifetime of the calling function: `<P as Parser<'a>>::Span: 'b`.

trait Buffer<'a> {
    type Token;
    type Span;

    fn peek<'b>(&'b mut self) -> Option<&'b Self::Token>
    where
        Self::Span: 'b;
}

trait Parser<'a> {
    type Token;
    type Span;
    type Buffer: Buffer<'a, Token = Self::Token, Span = Self::Span>;

    fn buffer(&mut self) -> &mut Self::Buffer;
}

struct Letters<'a>(std::str::Chars<'a>, char);

impl<'a> Buffer<'a> for Letters<'a> {
    type Token = char;
    type Span = &'a str;

    fn peek<'b>(&'b mut self) -> Option<&'b char>
    where
        &'a str: 'b,
    {
        match self.0.next() {
            Some(letter) => {
                self.1 = letter;
                Some(&self.1)
            }
            None => None,
        }
    }
}

struct Words<'a>(Letters<'a>);

impl<'a> Parser<'a> for Words<'a> {
    type Token = char;
    type Span = &'a str;
    type Buffer = Letters<'a>;

    fn buffer(&mut self) -> &mut Letters<'a> {
        &mut self.0
    }
}

fn more<'a, P: Parser<'a>>(parser: &mut P) -> bool {
    parser.buffer().peek().is_some()
}

/// The result keeps the borrow.
fn first<'a: 'b, 'b, P: Parser<'a>>(parser: &'b mut P) -> Option<&'b P::Token> {
    parser.buffer().peek()
}

#[cfg(unrelated)]
fn kept<'a: 'b, 'b, P: Parser<'a>>(parser: &mut P, _: &'b str) -> Option<&'b P::Token> {
    parser.buffer().peek()
}

fn main() {
    let text = String::from("ab");
    let mut words = Words(Letters(text.chars(), ' '));
    println!("{:?}", first(&mut words));
    println!("{} {}", more(&mut words), more(&mut words));
}
