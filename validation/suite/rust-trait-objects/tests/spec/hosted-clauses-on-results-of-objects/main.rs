//! A clause on `<S as Service<Request>>::Answer` serves a call that needs the
//! same of it, whatever types the arguments have: `Request` holds an object,
//! and others here a function pointer and an array of unknown length.

use std::fmt::Debug;

trait Body {
    fn length(&self) -> usize;
}

impl Body for &str {
    fn length(&self) -> usize {
        self.len()
    }
}

struct Request<B = Box<dyn Body>>(B);

type Callback = for<'t> fn(&'t str, &'static str) -> &'t str;

trait Service<R> {
    type Answer;
    fn call(&self, request: R) -> Self::Answer;
}

trait Factory<R> {
    type Service: Service<R>;
    fn service(&self) -> Self::Service;
}

fn boxed<R, S: Service<R>>(service: S, request: R) -> Box<dyn Debug>
where
    S::Answer: Debug + 'static,
{
    Box::new(service.call(request))
}

fn with_object<F: Factory<Request>>(factory: F) -> Box<dyn Debug>
where
    <F::Service as Service<Request>>::Answer: Debug + 'static,
{
    let request: Request = Request(Box::new("body"));
    boxed(factory.service(), request)
}

/// The object may borrow.
fn with_borrow<'a, F>(factory: F, text: &'a &'a str) -> Box<dyn Debug>
where
    F: Factory<&'a (dyn Body + 'a)>,
    <F::Service as Service<&'a (dyn Body + 'a)>>::Answer: Debug + 'static,
{
    boxed::<&'a (dyn Body + 'a), _>(factory.service(), text)
}

fn first<'t>(text: &'t str, _: &'static str) -> &'t str {
    text
}

fn with_pointer<F: Factory<Callback>>(factory: F) -> Box<dyn Debug>
where
    <F::Service as Service<Callback>>::Answer: Debug + 'static,
{
    boxed(factory.service(), first as Callback)
}

fn with_array<const N: usize, F>(factory: F, array: [&'static str; N]) -> Box<dyn Debug>
where
    F: Factory<[&'static str; N]>,
    <F::Service as Service<[&'static str; N]>>::Answer: Debug + 'static,
{
    boxed(factory.service(), array)
}

// The clause is about another lifetime.
#[cfg(shorter)]
fn denied<'a, F>(factory: F, text: &'a &'a str) -> Box<dyn Debug>
where
    F: Factory<&'a (dyn Body + 'a)>,
    <F::Service as Service<&'a (dyn Body + 'a)>>::Answer: Debug + 'a,
{
    boxed::<&'a (dyn Body + 'a), _>(factory.service(), text)
}

#[derive(Clone, Copy)]
struct Lengths;

impl<R> Factory<R> for Lengths
where
    Lengths: Service<R>,
{
    type Service = Lengths;
    fn service(&self) -> Lengths {
        Lengths
    }
}

impl Service<Request> for Lengths {
    type Answer = usize;
    fn call(&self, request: Request) -> usize {
        request.0.length()
    }
}

impl<'a> Service<&'a (dyn Body + 'a)> for Lengths {
    type Answer = (usize, char);
    fn call(&self, body: &'a (dyn Body + 'a)) -> (usize, char) {
        (body.length(), 'b')
    }
}

impl Service<Callback> for Lengths {
    type Answer = String;
    fn call(&self, callback: Callback) -> String {
        callback("called", "").to_string()
    }
}

impl<const N: usize> Service<[&'static str; N]> for Lengths {
    type Answer = [usize; N];
    fn call(&self, array: [&'static str; N]) -> [usize; N] {
        array.map(str::len)
    }
}

fn main() {
    println!("{:?}", with_object(Lengths));
    let text = String::from("text");
    println!("{:?}", with_borrow(Lengths, &text.as_str()));
    println!("{:?}", with_pointer(Lengths));
    println!("{:?}", with_array(Lengths, ["a", "bc", ""]));
}
