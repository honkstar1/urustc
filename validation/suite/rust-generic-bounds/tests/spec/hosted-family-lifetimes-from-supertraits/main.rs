//! The declaration `type Context<R: Role>: 'static` binds every definition.
//! `Link<R>` keeps the promise as `trait Role: 'static` does for `R`.

trait Role: 'static {
    fn name(&self) -> String;
}

trait Admin: Role {}

trait Protocol {
    type Context<R: Role>: Role;
    type Session<R: Admin>: Role;

    fn open<R: Role>(&self, role: R) -> Self::Context<R>;
    fn login<R: Admin>(&self, role: R) -> Self::Session<R>;
}

struct Link<R>(u8, R);

impl<R: Role> Role for Link<R> {
    fn name(&self) -> String {
        format!("{}/{}", self.0, self.1.name())
    }
}

struct Wire(u8);

impl Protocol for Wire {
    type Context<R: Role> = Link<R>;
    type Session<R: Admin> = Link<Link<R>>;

    fn open<R: Role>(&self, role: R) -> Link<R> {
        Link(self.0, role)
    }

    fn login<R: Admin>(&self, role: R) -> Link<Link<R>> {
        Link(self.0 + 1, self.open(role))
    }
}

struct User(String);

impl Role for User {
    fn name(&self) -> String {
        self.0.clone()
    }
}

impl Admin for User {}

/// The caller may keep a context for as long as it likes.
fn store<P: Protocol>(protocol: P, user: User, roles: &mut Vec<Box<dyn Role>>) {
    roles.push(Box::new(protocol.open(user)));
}

#[cfg(no_bound)]
trait Loose {
    type Context<R: Clone>: 'static;
}

#[cfg(no_bound)]
impl Loose for Wire {
    type Context<R: Clone> = Link<R>;
}

fn main() {
    let mut roles = Vec::new();
    store(Wire(1), User("one".to_string()), &mut roles);
    roles.push(Box::new(Wire(5).login(User("two".to_string()))));
    for role in &roles {
        println!("{}", role.name());
    }
}
