//! Two uses of a hidden type that differ in lifetimes alone are one type
//! when an implementation is selected. That holds for a type hidden in
//! another one, too. Lifetimes are compared afterwards.

trait Stream {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

/// The stream's items are results.
trait Results {
    type Ok;
    type Error;
    fn result(&mut self) -> Option<Result<Self::Ok, Self::Error>>;
}

impl<S: Stream<Item = Result<T, E>>, T, E> Results for S {
    type Ok = T;
    type Error = E;
    fn result(&mut self) -> Option<Result<T, E>> {
        self.next()
    }
}

trait Load {
    type Loaded;
    fn load(self) -> Self::Loaded;
}

trait LoadAny {
    type Any;
    fn load_any(self) -> Self::Any;
}

impl<L: Load<Loaded = T>, T> LoadAny for L {
    type Any = T;
    fn load_any(self) -> T {
        self.load()
    }
}

/// What is loaded first, and then the stream that this gives.
struct Steps<L, S>(Option<L>, Option<S>);

impl<L: LoadAny> Stream for Steps<L, L::Any>
where
    L::Any: Results<Error = &'static str>,
{
    type Item = Result<<L::Any as Results>::Ok, &'static str>;
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(load) = self.0.take() {
            self.1 = Some(load.load_any());
        }
        self.1.as_mut().and_then(|stream| stream.result())
    }
}

struct Flat<L: LoadAny>(Steps<L, L::Any>);

impl<L: LoadAny> Stream for Flat<L>
where
    Steps<L, L::Any>: Stream,
{
    type Item = <Steps<L, L::Any> as Stream>::Item;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

struct Map<S, F>(S, F);

impl<S: Stream, T, F: FnMut(S::Item) -> T> Stream for Map<S, F> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.next().map(&mut self.1)
    }
}

struct Numbers<'t>(std::str::Split<'t, char>);

impl Stream for Numbers<'_> {
    type Item = Result<u8, &'static str>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0
            .next()
            .map(|word| word.parse().map_err(|_| "no number"))
    }
}

struct Ready<T>(T);

impl<T> Load for Ready<T> {
    type Loaded = T;
    fn load(self) -> T {
        self.0
    }
}

fn numbers<'t>(text: &'t str) -> impl Load<Loaded = impl Stream<Item = Result<u8, &'static str>>> {
    Ready(Numbers(text.split(',')))
}

fn sum<S: Stream<Item = Result<u16, &'static str>>>(mut stream: S) -> Result<u16, &'static str> {
    let mut sum = 0;
    loop {
        match stream.next() {
            Some(Ok(number)) => sum += number,
            Some(Err(error)) => return Err(error),
            None => return Ok(sum),
        }
    }
}

fn wide_sum(text: &str) -> Result<u16, &'static str> {
    let flat = Flat(Steps(Some(numbers(text)), None));
    sum(Map(flat, |number: Result<u8, _>| number.map(u16::from)))
}

// The lifetimes still count: this stream reads `text`.
#[cfg(escaping)]
fn kept() -> impl Stream {
    let text = String::from("1,2");
    Flat(Steps(Some(numbers(&text)), None))
}

fn main() {
    println!("{:?}", wide_sum("200,100,7"));
    println!("{:?}", wide_sum("200,1e3"));
    #[cfg(escaping)]
    kept();
}
