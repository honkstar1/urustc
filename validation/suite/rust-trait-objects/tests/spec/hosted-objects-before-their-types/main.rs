//! A pointer becomes one to an object although its pointee isn't known: it is
//! the error of a `parse` whose result is open, an argument of a method's
//! declared result or an argument of a family.

use std::error::Error;
use std::fmt;

struct Failure(Box<dyn Error + Send + Sync>);

/// Only the result says that an integer is parsed, and that after the closure.
fn port(text: &str) -> Result<(u16, usize), Failure> {
    let number = text.parse().map_err(|error| Failure(Box::new(error)))?;
    Ok((number, text.len()))
}

fn ports(text: &str) -> Result<Vec<u16>, Box<dyn Error>> {
    let mut all = Vec::new();
    for part in text.split(',') {
        let number = match part.parse() {
            Ok(number) => number,
            Err(error) => return Err(Box::new(error)),
        };
        all.push(number);
    }
    Ok(all)
}

/// `as &_` is a coercion to the type that is expected here.
#[derive(Debug)]
struct Wrapped<E>(Option<E>);

impl<E: fmt::Debug> fmt::Display for Wrapped<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "wrapped {:?}", self.0)
    }
}

impl<E: Error + 'static> Error for Wrapped<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.as_ref().map(|error| error as &_)
    }
}

trait Deliver<M> {
    fn deliver(&self, message: M) -> u32;
}

/// `channel::<M>()` has the type `Self::Sender<M>`. Its bound makes it an object
/// before `M` is known.
trait Runtime {
    type Sender<M: Into<u32>>: Deliver<M> + 'static;
    fn channel<M: Into<u32>>(&self) -> Self::Sender<M>;

    fn spawn<M: Into<u32> + 'static>(&self, body: impl FnOnce(Address<M>) -> u32) -> u32 {
        let sender = self.channel();
        body(Address(Box::new(sender)))
    }
}

struct Address<M>(Box<dyn Deliver<M>>);

struct Add(u32);

impl<M: Into<u32>> Deliver<M> for Add {
    fn deliver(&self, message: M) -> u32 {
        self.0 + message.into()
    }
}

struct Local(u32);

impl Runtime for Local {
    type Sender<M: Into<u32>> = Add;
    fn channel<M: Into<u32>>(&self) -> Add {
        Add(self.0)
    }
}

impl Deliver<u16> for bool {
    fn deliver(&self, message: u16) -> u32 {
        u32::from(*self) + u32::from(message)
    }
}

fn main() {
    for text in ["8080", "x"] {
        match port(text) {
            Ok(found) => println!("{found:?}"),
            Err(Failure(error)) => println!("{error}"),
        }
    }
    println!("{:?} {}", ports("1,2").unwrap(), ports("1,y").unwrap_err());
    let error = Wrapped(Some(fmt::Error));
    println!("{error}: {}", error.source().unwrap());
    println!("{}", Local(40).spawn(|to: Address<u8>| to.0.deliver(2)));

    // The implementation for the later type decides the argument of the object.
    let on = Default::default();
    let object: &dyn Deliver<_> = &on;
    let decided: bool = on;
    println!("{} {decided}", object.deliver(7));

    #[cfg(no_impl)]
    {
        let text = Default::default();
        let object: &dyn Deliver<u16> = &text;
        println!("{}", object.deliver(1));
        let _: String = text;
    }
    #[cfg(never_known)]
    {
        let object: Box<dyn fmt::Debug> = Box::new("1".parse().unwrap());
        println!("{object:?}");
    }
}
