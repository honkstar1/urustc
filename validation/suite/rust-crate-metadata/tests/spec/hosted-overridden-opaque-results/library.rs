use std::fmt::{self, Display, Formatter};

struct Metres(u32);
struct Feet(u32);

impl Display for Metres {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} m", self.0)
    }
}

impl Display for Feet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} ft", self.0)
    }
}

pub trait Measure {
    fn number(&self) -> u32;

    /// An implementation may give a result of another type.
    fn length(&self) -> impl Display {
        Metres(self.number())
    }
}

pub struct Track(pub u32);
pub struct Plank(pub u32);

impl Measure for Track {
    fn number(&self) -> u32 {
        self.0
    }
}

impl Measure for Plank {
    fn number(&self) -> u32 {
        self.0
    }

    fn length(&self) -> impl Display {
        Feet(self.number())
    }
}

pub fn label(value: &impl Measure) -> String {
    format!("{} long", value.length())
}
