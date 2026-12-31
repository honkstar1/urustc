//! `Store<'page, 'text>` leaves out the argument `T = &'text str`. The
//! default has the lifetime that the path gives for `'text`.

trait Store<'page, 'text, T = &'text str> {
    type Kept;
    fn store(&'page self, value: T) -> Self::Kept;
}

struct Echo;

impl<'page, 'text, T> Store<'page, 'text, T> for Echo {
    type Kept = T;
    fn store(&'page self, value: T) -> T {
        value
    }
}

/// `Kept` is `&'text str`.
fn keep<'page, 'text>(_: &'page Echo, text: &'text str) -> <Echo as Store<'page, 'text>>::Kept {
    text
}

/// `value` is a `&'text str` here too.
fn store<'page, 'text>(echo: &'page Echo, value: &'text str) -> &'text str {
    <Echo as Store<'page, 'text>>::store(echo, value)
}

/// A path that isn't qualified leaves `T` to inference instead, here as
/// `&'page str`.
fn store_any<'page, 'text>(echo: &'page Echo, value: &'page str, _: &'text str) -> &'page str {
    Store::<'page, 'text>::store(echo, value)
}

/// Were the default's lifetime lost, this would compile and the result would
/// be a freed string.
#[cfg(freed)]
fn freed() -> &'static str {
    fn longer<'text>(text: &'text str) -> <Echo as Store<'text, 'static>>::Kept {
        text
    }
    let text = String::from("freed when the function returns");
    longer(&text)
}

/// `store` takes a `&'text str`.
#[cfg(other_lifetime)]
fn other<'page, 'text>(echo: &'page Echo, value: &'page str, _: &'text str) -> &'page str {
    <Echo as Store<'page, 'text>>::store(echo, value)
}

/// `S::Kept` is a `u8`, which does not say that `'text` outlives `'page`.
#[cfg(known_member)]
fn known<'page, 'text, S>(_: S::Kept, text: &'text str) -> &'page str
where
    S: Store<'page, 'text, &'page &'text str, Kept = u8>,
{
    text
}

fn main() {
    let text = String::from("a line");
    let kept = {
        let echo = Echo;
        println!("{}", store_any(&echo, "a page", &text));
        store(&echo, keep(&echo, &text))
    };
    println!("{kept}");
    #[cfg(freed)]
    println!("{}", freed());
}
