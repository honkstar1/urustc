//! The elements of an array share their type. One element's pending goal says
//! what the next one is expected to be, also for the fields of a tuple.
use std::borrow::Cow;

struct Title(String);
impl AsRef<str> for Title {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

trait View<T: ?Sized> {
    fn view(&self) -> &T;
}
impl View<[u8]> for Title {
    fn view(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

/// `Cow<str>` has one `AsRef` impl. So `r.as_ref()` is a `&str`, and `&path`,
/// a `&String`, is coerced to that.
fn lines(root: Cow<str>, path: String) -> Vec<String> {
    let mut lines = Vec::new();
    for (key, text) in [("root", root.as_ref()), ("path", &path)] {
        lines.push(format!("{key}={text}"));
    }
    lines
}

/// The same a level deeper, and after more than one element.
fn lengths(title: &Title, name: &String, bytes: &Vec<u8>) -> usize {
    let pairs = [
        (1, (title.as_ref(), 'a')),
        (2, (name, 'b')),
        (3, (name, 'c')),
    ];
    let views = vec![(title.view(), 1), (bytes, 2), (&[1, 2, 3], 3)];
    let mut sum = 0;
    for (weight, (text, _)) in pairs {
        sum += weight * text.len();
    }
    for (view, weight) in views {
        sum += 100 * weight * view.len();
    }
    sum
}

/// With a second impl the goal decides nothing. `bytes` then stays a
/// `&Vec<u8>`, which no impl views.
#[cfg(second)]
impl View<u8> for Title {
    fn view(&self) -> &u8 {
        &7
    }
}

fn main() {
    println!("{:?}", lines(Cow::Borrowed("/"), String::from("a/b")));
    let title = Title(String::from("title"));
    println!("{}", lengths(&title, &String::from("name"), &vec![0; 4]));
}
