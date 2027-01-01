//! A trait whose list of supertraits also bounds their associated types.

/// Where files are. It can be shared.
pub trait Medium: Clone {
    fn name(&self) -> String;
}

pub trait File {
    type Medium;
    fn medium(&self) -> &Self::Medium;
    fn size(&self) -> u32;
}

/// The medium is a `Medium`, not the file, which may not be `Clone`.
pub trait Stored: File<Medium: Medium> {
    fn place(&self) -> String {
        format!("{} bytes on {}", self.size(), self.medium().name())
    }
}

#[derive(Clone)]
pub struct Disk(pub char);

impl Medium for Disk {
    fn name(&self) -> String {
        format!("disk {}", self.0)
    }
}

pub struct Image {
    pub disk: Disk,
    pub size: u32,
}

impl File for Image {
    type Medium = Disk;
    fn medium(&self) -> &Disk {
        &self.disk
    }
    fn size(&self) -> u32 {
        self.size
    }
}

impl Stored for Image {}
