//! `trait Stored: File<Medium: Medium>` of a library bounds the associated
//! type: a `T: Stored` needs no `T: Medium`, and does not give it either.

use files::{Disk, File, Image, Medium, Stored};

/// A file with a medium for its copies.
struct Backup<F: Stored> {
    file: F,
    to: F::Medium,
}

impl<F: Stored> Backup<F> {
    fn new(file: F) -> Self {
        let to = file.medium().clone();
        Backup { file, to }
    }

    fn show(&self) -> String {
        format!("{} to {}", self.file.place(), self.to.name())
    }
}

fn disk() -> Backup<Image> {
    let image = Image {
        disk: Disk('a'),
        size: 7,
    };
    Backup::new(image)
}

/// Its medium is no `Medium`.
struct Note;

impl File for Note {
    type Medium = u8;
    fn medium(&self) -> &u8 {
        &1
    }
    fn size(&self) -> u32 {
        2
    }
}

#[cfg(other_medium)]
impl Stored for Note {}

#[cfg(copied_file)]
fn copied<F: Stored>(file: &F) -> F {
    file.clone()
}

#[cfg(named_file)]
fn named<F: Stored>(file: &F) -> String {
    file.name()
}

fn main() {
    let mut backup = disk();
    println!("{}", backup.show());
    backup.to = Disk('b');
    println!("{}", backup.show());
    println!("{}", Note.size() + u32::from(*Note.medium()));
}
