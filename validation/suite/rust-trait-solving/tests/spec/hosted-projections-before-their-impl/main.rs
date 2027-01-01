//! `Meter::total` returns the unit of `Volts`, whose impl comes last. The impl
//! for all `T: Plain` is read before, and it matches `Volts` as well. It is no
//! choice, as `Volts: Plain` fails.

trait Measure {
    type Unit;
    fn unit(&self) -> Self::Unit;
}

trait Plain {
    fn steps(&self) -> u8;
}

impl<T: Plain> Measure for T {
    type Unit = u8;
    fn unit(&self) -> u8 {
        self.steps()
    }
}

trait Device {
    type Value: Measure;
    fn total(&self) -> <Self::Value as Measure>::Unit;
}

struct Meter(Vec<Volts>);

impl Device for Meter {
    type Value = Volts;
    fn total(&self) -> f64 {
        self.0.iter().map(Measure::unit).sum()
    }
}

/// A header may name the unit too.
impl From<<Volts as Measure>::Unit> for Volts {
    fn from(unit: f64) -> Volts {
        Volts((unit * 1000.0) as u32)
    }
}

struct Counter(Vec<Ticks>);

impl Device for Counter {
    type Value = Ticks;
    fn total(&self) -> u8 {
        self.0.iter().map(Measure::unit).sum()
    }
}

struct Ticks(u8);

/// Here it does apply.
impl Plain for Ticks {
    fn steps(&self) -> u8 {
        self.0
    }
}

struct Volts(u32);

impl Measure for Volts {
    type Unit = f64;
    fn unit(&self) -> f64 {
        f64::from(self.0) / 1000.0
    }
}

fn show<D: Device>(device: &D) -> String
where
    <D::Value as Measure>::Unit: std::fmt::Display,
{
    format!("<{}>", device.total())
}

fn main() {
    println!("{}", show(&Meter(vec![Volts(1500), Volts(250)])));
    println!("{}", show(&Counter(vec![Ticks(3), Ticks(4)])));
    println!("{}", Volts::from(0.5).0);
}
