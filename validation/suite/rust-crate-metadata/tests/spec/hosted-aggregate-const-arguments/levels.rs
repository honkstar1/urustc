#![feature(adt_const_params)]
#![allow(incomplete_features)]

use std::marker::ConstParamTy;

/// Declared after an item whose const parameter has it as its type.
pub struct Filter<const L: Level<u8>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ConstParamTy)]
pub enum Level<T> {
    Off,
    At(T),
    Between { low: T, high: T },
}

pub trait Accepts<const L: Level<u8>> {
    fn limit(&self) -> Level<u8> {
        L
    }
}

impl Accepts<{ Level::At(3) }> for str {}

impl Accepts<{ Level::Between { low: 1, high: 4 } }> for [u8] {}

pub fn limit<T: Accepts<L> + ?Sized, const L: Level<u8>>(of: &T) -> Level<u8> {
    of.limit()
}

impl<const L: Level<u8>> Filter<L> {
    pub const LEVEL: Level<u8> = L;

    pub fn passes(&self, x: u8) -> bool {
        match L {
            Level::Off => true,
            Level::At(level) => x == level,
            Level::Between { low, high } => (low..=high).contains(&x),
        }
    }
}

pub fn narrow() -> Filter<{ Level::Between { low: 5, high: 6 } }> {
    Filter
}

pub fn only_narrow(filter: Filter<{ Level::Between { low: 5, high: 6 } }>) -> [bool; 3] {
    [4, 5, 7].map(|x| filter.passes(x))
}
