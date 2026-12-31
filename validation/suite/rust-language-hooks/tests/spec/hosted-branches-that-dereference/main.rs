//! A method with `&self` gives a `&Level` out of a field `&mut Gauge`, where
//! `Gauge` dereferences to `Level`. In each branch of an `if` or a `match` the
//! field is only read: it calls `deref` and not `deref_mut`.

use std::cell::Cell;
use std::ops::{Deref, DerefMut};

struct Level(u32);

struct Gauge {
    level: Level,
    reads: Cell<u32>,
    writes: u32,
}

impl Gauge {
    fn new(level: u32) -> Gauge {
        Gauge {
            level: Level(level),
            reads: Cell::new(0),
            writes: 0,
        }
    }
}

impl Deref for Gauge {
    type Target = Level;
    fn deref(&self) -> &Level {
        self.reads.set(self.reads.get() + 1);
        &self.level
    }
}

impl DerefMut for Gauge {
    fn deref_mut(&mut self) -> &mut Level {
        self.writes += 1;
        &mut self.level
    }
}

enum Side<'a> {
    Left(Panel<'a>),
    Right {
        panel: Panel<'a>,
        spare: Option<&'a mut Gauge>,
    },
}

struct Panel<'a> {
    gauge: &'a mut Gauge,
}

impl Side<'_> {
    fn level(&self) -> &Level {
        match self {
            Side::Left(panel) => panel.gauge,
            Side::Right {
                spare: Some(spare), ..
            } => {
                println!("spare");
                spare
            }
            Side::Right { panel, .. } => {
                if panel.gauge.reads.get() > 0 {
                    println!("again");
                    panel.gauge
                } else {
                    panel.gauge
                }
            }
        }
    }

    /// Here the branches do change the gauges.
    fn level_mut(&mut self) -> &mut Level {
        match self {
            Side::Left(panel) => panel.gauge,
            Side::Right { panel, .. } => panel.gauge,
        }
    }

    #[cfg(shared)]
    fn wrong(&self) -> &mut Level {
        match self {
            Side::Left(panel) => panel.gauge,
            Side::Right { panel, .. } => panel.gauge,
        }
    }
}

#[cfg(lives_longer)]
fn wrong<'a>(panel: &Panel<'a>, first: bool) -> &'a Level {
    if first { panel.gauge } else { panel.gauge }
}

fn show(name: &str, side: &Side) {
    println!("{name} {}", side.level().0);
}

fn main() {
    let (mut one, mut two, mut three) = (Gauge::new(1), Gauge::new(2), Gauge::new(3));
    let mut left = Side::Left(Panel { gauge: &mut one });
    show("left", &left);
    left.level_mut().0 += 10;
    show("left", &left);
    let mut right = Side::Right {
        panel: Panel { gauge: &mut two },
        spare: None,
    };
    show("right", &right);
    show("right", &right);
    right.level_mut().0 += 20;
    if let Side::Right { spare, .. } = &mut right {
        *spare = Some(&mut three);
    }
    show("right", &right);
    for gauge in [one, two, three] {
        println!("{} {} {}", gauge.level.0, gauge.reads.get(), gauge.writes);
    }
}
