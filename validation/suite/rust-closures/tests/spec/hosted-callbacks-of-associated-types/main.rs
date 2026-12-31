//! An implementation can say what a callback is: `type Handler = Box<dyn
//! FnMut(&Link, u8) -> bool>`. The closure that is passed for it takes a
//! `&Link` of any lifetime, as it would if the signature named the box.

struct Link {
    name: String,
}

trait Receive {
    type Handler;
    type Name;
    fn start(&self, handler: Self::Handler) -> u32;
    fn named(&self, name: Self::Name) -> String;
}

impl Receive for Link {
    type Handler = Box<dyn FnMut(&Link, u8) -> bool>;
    type Name = for<'n> fn(&'n Link) -> &'n str;

    fn start(&self, mut handler: Self::Handler) -> u32 {
        let mut calls = 0;
        loop {
            calls += 1;
            let copy = Link {
                name: format!("{}{calls}", self.name),
            };
            if !handler(&copy, calls) {
                return calls.into();
            }
        }
    }

    fn named(&self, name: Self::Name) -> String {
        name(self).to_uppercase()
    }
}

struct Session {
    log: Vec<String>,
    limit: u8,
}

impl Session {
    fn handle(&mut self, link: &Link, call: u8) -> bool {
        self.log.push(link.name.clone());
        if call == self.limit {
            println!("{:?}", self.log);
        }
        call < self.limit
    }

    fn serve(mut self, link: &Link) -> u32 {
        link.start(Box::new(move |link, call| self.handle(link, call)))
    }
}

/// The type has its lifetimes wherever it is written.
fn annotated() -> bool {
    let mut handler: <Link as Receive>::Handler =
        Box::new(|link, call| link.name.len() > call.into());
    handler(
        &Link {
            name: String::new(),
        },
        0,
    )
}

/// A closure for one lifetime only is no such callback.
#[cfg(one_lifetime)]
fn wrong<'l>(link: &'l Link) -> u32 {
    link.start(Box::new(|_: &'l Link, _| false))
}

/// What is lent for a call stays in it.
#[cfg(kept_input)]
fn wrong(link: &Link) -> u32 {
    let mut kept = Vec::new();
    link.start(Box::new(move |link, _| {
        kept.push(link);
        false
    }))
}

fn main() {
    let link = Link {
        name: "link".to_string(),
    };
    let session = Session {
        log: Vec::new(),
        limit: 3,
    };
    println!("{}", session.serve(&link));
    println!("{} {}", link.named(|link| &link.name[1..]), annotated());
}
