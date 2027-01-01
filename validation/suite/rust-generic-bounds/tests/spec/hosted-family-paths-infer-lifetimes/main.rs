//! `F::Queue::new()` leaves out the lifetime and the type of the family
//! `Queue<'f, T>`. Both are inferred from the later uses of the value, also
//! where the type is a borrow.

trait Queue<'f, T>: Sized {
    type File;
    fn new() -> Self;
    fn push(&mut self, tag: T, file: &'f Self::File);
    fn pop(&mut self) -> Option<(T, String)>;
}

trait Files: Sized {
    type Queue<'f, T>: Queue<'f, T, File = Self>
    where
        Self: 'f;
}

/// The entries borrow `names` for `'n` and the queue borrows `files`. No
/// lifetime of the path is written, and none is `'static`.
fn read_all<'n, F: Files>(files: &F, names: &'n [String], found: &mut Vec<(&'n str, String)>) {
    let mut queue = F::Queue::new();
    for name in names {
        queue.push(name.as_str(), files);
    }
    while let Some((name, text)) = queue.pop() {
        found.push((name, text));
    }
}

/// `'_` and `_` ask for the same.
fn read_one<F: Files>(files: &F, tag: &u32) -> String {
    let mut queue = F::Queue::<'_, _>::new();
    queue.push(tag, files);
    queue
        .pop()
        .map(|(tag, text)| format!("{tag} {text}"))
        .unwrap_or_default()
}

/// A written type is not inferred: these tags live as long as `'n`.
#[cfg(written)]
fn written<'n, F: Files>(files: &F, _names: &'n str) {
    let local = String::from("local");
    let mut queue = F::Queue::<'_, &'n str>::new();
    queue.push(local.as_str(), files);
}

/// The inferred type is one type for all uses of `queue`.
#[cfg(escapes)]
fn escapes<'n, F: Files>(files: &F, name: &'n str) -> Option<&'n str> {
    let local = String::from("local");
    let mut queue = F::Queue::new();
    queue.push(name, files);
    queue.push(local.as_str(), files);
    queue.pop().map(|(name, _)| name)
}

struct Disk {
    text: &'static str,
}

struct Waiting<'f, T>(Vec<(T, &'f Disk)>);

impl<'f, T> Queue<'f, T> for Waiting<'f, T> {
    type File = Disk;

    fn new() -> Self {
        Waiting(Vec::new())
    }

    fn push(&mut self, tag: T, file: &'f Disk) {
        self.0.push((tag, file));
    }

    fn pop(&mut self) -> Option<(T, String)> {
        let (tag, file) = self.0.pop()?;
        Some((tag, format!("{}{}", file.text, self.0.len())))
    }
}

impl Files for Disk {
    type Queue<'f, T> = Waiting<'f, T>;
}

fn main() {
    let disk = Disk { text: "block " };
    let names = ["a", "b"].map(String::from);
    let mut found = Vec::new();
    read_all(&disk, &names, &mut found);
    println!("{found:?}");
    println!("{}", read_one(&disk, &7));
}
