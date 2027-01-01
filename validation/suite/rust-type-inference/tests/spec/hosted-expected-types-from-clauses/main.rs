//! Before a call's arguments are typed, the clauses that are pending may decide
//! the type it is expected to give. `serve(Echo, Request(Box::new("text")))`
//! makes a `Request<Box<dyn Body>>`, the one request that `Echo` serves.

trait Body {
    fn size(&self) -> usize;
}

impl Body for &str {
    fn size(&self) -> usize {
        self.len()
    }
}

impl Body for [u8; 3] {
    fn size(&self) -> usize {
        3
    }
}

struct Request<B = Box<dyn Body>>(B);

impl<B> Request<B> {
    fn new(body: B) -> Self {
        Request(body)
    }
}

trait Service<R> {
    fn call(&self, request: R) -> usize;
}

struct Echo;

impl Service<Request> for Echo {
    fn call(&self, request: Request) -> usize {
        request.0.size()
    }
}

struct Both;

impl Service<Request> for Both {
    fn call(&self, request: Request) -> usize {
        request.0.size()
    }
}

impl Service<Request<u8>> for Both {
    fn call(&self, request: Request<u8>) -> usize {
        usize::from(request.0)
    }
}

fn serve<R, S: Service<R>>(service: S, request: R) -> usize {
    service.call(request)
}

struct Server<S>(S);

impl<S> Server<S> {
    fn serve<R>(&self, request: R) -> usize
    where
        S: Service<R>,
    {
        self.0.call(request)
    }
}

fn main() {
    println!("{}", serve(Echo, Request(Box::new("a text"))));
    println!("{}", serve(Echo, Request(Box::new([1, 2, 3]))));
    println!("{}", Server(Echo).serve(Request::new(Box::new("text"))));
    println!("{}", serve(Both, Request(9)));

    // Two implementations decide nothing.
    #[cfg(two)]
    println!("{}", serve(Both, Request(Box::new("a text"))));
}
