//! A builder whose type records what is set. No name of these states is
//! published.

pub use states::{Codes, Request, Table};

mod states {
    pub struct Unset;
    pub struct Port(u32);

    pub struct Request<P>(P);

    impl Request<Unset> {
        pub const DEFAULT: u32 = 80;

        pub fn new() -> Self {
            Request(Unset)
        }
    }

    impl Default for Request<Port> {
        fn default() -> Self {
            Request(Port(Self::new() * Request::<Unset>::DEFAULT))
        }
    }

    impl<P> Request<P> {
        pub fn port(self, port: u32) -> Request<Port> {
            Request(Port(port))
        }
    }

    impl Request<Port> {
        // The public `new` of the other state is the only one for a client.
        fn new() -> u32 {
            100
        }

        pub fn send(&self) -> String {
            format!("port {}", self.number())
        }

        fn number(&self) -> u32 {
            self.0.0
        }
    }

    pub struct Code(u32);

    impl Code {
        pub fn number(&self) -> u32 {
            self.0
        }
    }

    pub trait Codes<C> {
        fn first(&self) -> C;
    }

    impl Codes<Code> for str {
        fn first(&self) -> Code {
            Code(self.len() as u32)
        }
    }

    pub trait Table {
        const ROWS: u32;
    }

    impl Table for Vec<Code> {
        const ROWS: u32 = 7;
    }

    impl Table for (Code, u8) {
        const ROWS: u32 = 2;
    }
}
