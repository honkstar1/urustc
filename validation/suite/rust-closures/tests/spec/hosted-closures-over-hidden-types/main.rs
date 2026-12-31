//! A closure may take or hold a value whose type is hidden, as `impl Word`.
//! When all hidden types are known, some of a body's goals are proved again.
//! The closure has then to fit its bound as before.

trait Load {
    type Loaded;
    fn load(&self) -> Self::Loaded;
}

#[derive(Clone, Copy)]
struct Ready<T>(T);

impl<T: Copy> Load for Ready<T> {
    type Loaded = T;
    fn load(&self) -> T {
        self.0
    }
}

trait Word: Copy {
    fn length(&self) -> usize;
}

impl Word for &str {
    fn length(&self) -> usize {
        self.len()
    }
}

fn word<'t>(text: &'t str) -> impl Word + 't {
    text
}

#[derive(Clone, Copy)]
struct Map<S, F>(S, F);

impl<S: Load, T, F: Fn(S::Loaded) -> T> Load for Map<S, F> {
    type Loaded = T;
    fn load(&self) -> T {
        (self.1)(self.0.load())
    }
}

/// Has a field of what the closure of a `Map` returns.
struct Kept<L: Load>(L, Option<L::Loaded>);

fn send<T: Send>(value: T) -> T {
    value
}

/// `Send` asks for the fields, behind `impl Word` too.
fn kept_length(text: &str) -> usize {
    let load = Map(Ready(word(text)), |word| word);
    let kept = send(Kept(load, None));
    let Kept(load, none) = kept;
    none.unwrap_or(load.load()).length()
}

/// Whether a closure is `Clone` is known after the body that has it, and
/// whether `three` gives a `Send` type after that of `three`. So the
/// implementation is looked for again after both.
struct Plus<S, F>(S, F);

impl<S: Load<Loaded = usize> + Send, F: Fn(usize) -> usize + Clone> Load for Plus<S, F> {
    type Loaded = usize;
    fn load(&self) -> usize {
        self.1.clone()(self.0.load())
    }
}

fn more(text: String) -> impl Load<Loaded = usize> {
    Plus(three(), move |number| number + text.len())
}

fn three() -> impl Load<Loaded = usize> {
    Ready(3)
}

trait Step<A> {
    type Next;
    fn step(&self, from: A) -> Self::Next;
}

impl<A, R, F: Fn(A) -> R> Step<A> for F {
    type Next = R;
    fn step(&self, from: A) -> R {
        self(from)
    }
}

/// Here the closure's input is hidden as well.
struct Then<S, F>(S, F);

impl<S: Load, F: Step<S::Loaded> + Clone> Load for Then<S, F>
where
    F::Next: Load + Send,
{
    type Loaded = <F::Next as Load>::Loaded;
    fn load(&self) -> Self::Loaded {
        self.1.clone().step(self.0.load()).load()
    }
}

struct Measured<W>(W);

impl<W: Word> Load for Measured<W> {
    type Loaded = usize;
    fn load(&self) -> usize {
        self.0.length()
    }
}

fn measured() -> impl Load<Loaded = usize> {
    Then(hidden(), |word| Measured(word))
}

fn hidden() -> impl Load<Loaded = impl Word> {
    Ready("river")
}

// What the closure captured is no `Clone`.
#[cfg(no_clone)]
fn denied(lock: NoClone) -> impl Load<Loaded = usize> {
    Plus(three(), move |number| {
        let _lock = &lock;
        number
    })
}
#[cfg(no_clone)]
struct NoClone;

// What the result holds is no `Send`.
#[cfg(no_send)]
fn denied() -> impl Load<Loaded = usize> {
    Then(shared(), |word| Measured(word))
}
#[cfg(no_send)]
fn shared() -> impl Load<Loaded = impl Word> {
    Ready(Raw(std::ptr::null()))
}
#[cfg(no_send)]
#[derive(Clone, Copy)]
struct Raw(*const u8);
#[cfg(no_send)]
impl Word for Raw {
    fn length(&self) -> usize {
        self.0.addr()
    }
}

fn main() {
    println!("{}", kept_length("lake"));
    println!("{}", more(String::from("sea")).load());
    println!("{}", measured().load());
}
