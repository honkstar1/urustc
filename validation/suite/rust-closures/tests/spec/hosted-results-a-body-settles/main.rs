//! The result of `|lines: &'r mut (&'a str, &'b str)| -> &'r str` has to live
//! for `'r`, which `'a` and `'b` both outlive. What the closure stores in the
//! first line outlives `'a` and so `'r`: it can return that as well.

type Lines<'a, 'b> = (&'a str, &'b str);

fn edit<'a, 'b, F>(lines: &mut Lines<'a, 'b>, change: F) -> usize
where
    F: for<'r> Fn(&'r mut Lines<'a, 'b>) -> &'r str,
{
    change(lines).len()
}

fn replace_first<'a>(title: &'a str, lines: &mut Lines<'a, '_>) -> usize {
    edit(lines, |lines| {
        lines.0 = title;
        title
    })
}

/// Only the caller could say that `title` outlives `'r`, and it knows nothing
/// of `'r` but what outlives it: `title` would have to outlive both lines.
#[cfg(not_stored)]
fn measure<'a>(title: &'a str, lines: &mut Lines<'a, '_>) -> usize {
    edit(lines, |_| title)
}

/// The text a host keeps for `'text`.
trait Host<'text> {
    fn current(&mut self) -> &mut &'text str;
}

impl<'text> Host<'text> for Vec<&'text str> {
    fn current(&mut self) -> &mut &'text str {
        &mut self[0]
    }
}

struct Access<'a, H> {
    host: &'a mut H,
    changes: u32,
}

fn change<'text, S>(
    state: &mut S,
    current: impl Fn(&mut S) -> &mut &'text str,
    count: impl FnOnce(&mut S) -> u32,
) -> u32 {
    let text = current(state);
    *text = text.trim();
    count(state)
}

impl<'text, H: Host<'text>> Access<'_, H> {
    /// The `&mut &'text str` is an item of `*access.host`.
    fn trim(&mut self) -> u32 {
        change(
            self,
            |access| access.host.current(),
            |access| {
                access.changes += 1;
                access.changes
            },
        )
    }
}

fn main() {
    let title = String::from("title");
    let second = String::from("second");
    let mut kept = "first";
    {
        let mut lines = (kept, second.as_str());
        println!("{} {lines:?}", replace_first(&title, &mut lines));
        kept = lines.0;
    }
    println!("{kept}");
    let mut texts = vec!["  text ", " other "];
    let mut access = Access {
        host: &mut texts,
        changes: 1,
    };
    println!("{} {}", access.trim(), access.trim());
    println!("{texts:?}");
}
