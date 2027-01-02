//! Items declared before the generic type of their const parameter.

#![feature(adt_const_params)]
#![allow(incomplete_features)]

use std::marker::ConstParamTy;

struct Window<const S: Span<u8, 2>>;

type Single<T> = Span<T, 1>;

trait Covers<const S: Single<char>> {
    const FIRST: char = S.start;
    fn covers<const AT: Single<u16>>(&self) -> u16 {
        AT.start + AT.ends[0] as u16
    }
}

impl<const S: Span<u8, 2>>
    Covers<
        {
            Span {
                start: 'b',
                ends: [1],
            }
        },
    > for Window<S>
{
}

impl<const S: Span<u8, 2>> Window<S> {
    fn total(&self) -> u8 {
        S.start + S.ends[0] + S.ends[1]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, ConstParamTy)]
struct Span<T, const N: usize> {
    start: T,
    ends: [u8; N],
}

fn start<const S: Single<bool>>() -> bool {
    S.start
}

fn main() {
    let window = Window::<
        {
            Span {
                start: 1,
                ends: [2, 3],
            }
        },
    >;
    println!("{}", window.total());
    println!(
        "{}",
        window.covers::<{
            Span {
                start: 500,
                ends: [7],
            }
        }>()
    );
    println!(
        "{}",
        <Window<
            {
                Span {
                    start: 1,
                    ends: [2, 3],
                }
            },
        > as Covers<_>>::FIRST
    );
    println!(
        "{}",
        start::<
            {
                Span {
                    start: true,
                    ends: [0],
                }
            },
        >()
    );
}
