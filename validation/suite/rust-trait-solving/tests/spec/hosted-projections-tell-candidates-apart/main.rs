//! Lookup compares candidates by the normal forms of associated types. One is
//! the argument of an inherent implementation here, and others show that a
//! second trait with a method of the same name doesn't apply.

struct Modulus<const P: u32>;
struct Field<M>(u32, Option<M>);

impl Field<Modulus<7>> {
    fn parse(text: &str) -> u32 {
        Field::<Modulus<7>>(text.len() as u32 % 7, None).0
    }
}

impl Field<Modulus<5>> {
    fn parse(text: &str) -> u32 {
        Field::<Modulus<5>>(text.len() as u32 % 5, None).0
    }
}

trait Curve {
    type Base;
    fn order() -> u32;
}

struct Small;
struct Twisted;

impl Curve for Small {
    type Base = Modulus<5>;
    fn order() -> u32 {
        Field::<Self::Base>::parse("12345678")
    }
}

impl Curve for Twisted {
    type Base = Modulus<7>;
    fn order() -> u32 {
        Field::<Self::Base>::parse("12345678") + Field::<<Small as Curve>::Base>::parse("123")
    }
}

trait Service<Request> {
    type Response;
    fn ready(&mut self) -> bool;
}

/// A service whose responses are services. It has a `ready` of its own.
trait Maker<Target, Request> {
    fn ready(&mut self) -> bool;
}

impl<M, S, Target, Request> Maker<Target, Request> for M
where
    M: Service<Target, Response = S>,
    S: Service<Request>,
{
    fn ready(&mut self) -> bool {
        !Service::ready(self)
    }
}

struct Buffer<S>(S, u32);

impl<S: Service<Request>, Request> Service<Request> for Buffer<S> {
    type Response = S::Response;
    fn ready(&mut self) -> bool {
        self.1 += 1;
        self.0.ready()
    }
}

/// No bound says that `S::Response` is a service, so `Buffer<S>` is no maker.
fn poll<S: Service<u8>>(buffer: &mut Buffer<S>) -> bool {
    buffer.ready()
}

#[cfg(both_apply)]
fn both<S: Service<u8, Response: Service<u8>>>(buffer: &mut Buffer<S>) -> bool {
    buffer.ready()
}

trait Discover {
    type Found;
}

struct Pool<M>(M);

impl<M: Discover> Discover for Pool<M> {
    type Found = M::Found;
}

struct Balance<D, Request>(D, Vec<Request>);

/// `Response` can only be compared once `D::Found` is known.
impl<D: Discover<Found: Service<Request>>, Request> Service<Request> for Balance<D, Request> {
    type Response = <D::Found as Service<Request>>::Response;
    fn ready(&mut self) -> bool {
        !self.1.is_empty()
    }
}

fn balance<M, Request>(pool: &mut Balance<Pool<M>, Request>) -> bool
where
    M: Discover<Found: Service<Request>>,
{
    pool.ready()
}

struct Echo;

impl Service<u8> for Echo {
    type Response = u8;
    fn ready(&mut self) -> bool {
        true
    }
}

impl Discover for Echo {
    type Found = Echo;
}

struct Connect;

impl Service<()> for Connect {
    type Response = Echo;
    fn ready(&mut self) -> bool {
        true
    }
}

fn main() {
    println!("{} {}", Small::order(), Twisted::order());
    let mut buffer = Buffer(Echo, 0);
    println!("{} {}", poll(&mut buffer), buffer.1);
    println!("{}", balance(&mut Balance(Pool(Echo), vec![1u8])));
    println!("{}", Maker::<(), u8>::ready(&mut Connect));
}
