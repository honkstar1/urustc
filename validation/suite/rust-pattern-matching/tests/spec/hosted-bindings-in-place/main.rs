//! Bindings that move a part out of the result of a call.
//!
//! Nothing else names the result, so a binding can be that part of it instead
//! of a copy. The functions `m_…` need no copy; `k_…` need one, for the values
//! they print would be others without it.

use std::hint::black_box;

#[derive(Clone, Copy, Debug)]
struct Hit {
    name: &'static str,
    at: [f32; 7],
}

#[derive(Debug)]
struct Owned {
    text: String,
    cells: [u64; 3],
}

struct Loud(u64, [u64; 4]);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("  drop {}", self.0);
        self.0 = 99;
    }
}

#[inline(never)]
fn hit(n: u32) -> Option<Hit> {
    (n % 3 != 0).then(|| Hit {
        name: "hit",
        at: [n as f32; 7],
    })
}

#[inline(never)]
fn owned(n: u64) -> Result<Owned, u32> {
    if n % 2 == 1 {
        return Err(n as u32);
    }
    Ok(Owned {
        text: format!("t{n}"),
        cells: [n; 3],
    })
}

#[inline(never)]
fn pair(n: u64) -> (Loud, Loud, u64) {
    (Loud(n, [n; 4]), Loud(n + 10, [n; 4]), n)
}

#[inline(never)]
fn counted(n: u64) -> (Loud, u64) {
    (Loud(n, [n; 4]), n + 1)
}

#[inline(never)]
fn show<T: std::fmt::Debug>(value: &T) {
    println!("{value:?}");
}

#[unsafe(no_mangle)]
#[inline(never)]
fn m_if(n: u32) {
    if let Some(mut h) = hit(n) {
        h.at[1] = 0.5;
        show(&h);
    }
}

#[unsafe(no_mangle)]
#[inline(never)]
fn m_loop(mut n: u32) {
    while let Some(h) = hit(n) {
        show(&h.at[6]);
        n += 1;
    }
}

#[unsafe(no_mangle)]
#[inline(never)]
fn m_try(n: u64) -> Result<(), u32> {
    let mut o = owned(n)?;
    o.text.push('!');
    show(&o);
    Ok(())
}

// Each arm has a part of its own.
#[unsafe(no_mangle)]
#[inline(never)]
fn m_match(n: u64) -> u64 {
    match owned(n) {
        Ok(mut o) => {
            o.cells[2] += 1;
            show(&o);
            o.cells[2]
        }
        Err(e) => u64::from(e),
    }
}

// Two parts of one result, of which one is destroyed early.
#[unsafe(no_mangle)]
#[inline(never)]
fn m_two(n: u64) {
    let (first, mut second, _) = pair(n);
    second.0 += 100;
    println!("  {} {}", first.0, second.0);
    drop(first);
    println!("  then {}", second.1[3]);
}

// The whole and a part of it.
#[unsafe(no_mangle)]
#[inline(never)]
fn k_whole(n: u32) {
    if let all @ Some(mut one) = hit(n) {
        one.at[0] = -1.0;
        one.name = "changed";
        show(&all);
        show(&one);
    }
}

// `last` still has its old value while the call makes the next one.
#[unsafe(no_mangle)]
#[inline(never)]
fn k_assigned(end: u64) {
    let mut last;
    let mut n = 3;
    loop {
        (last, n) = counted(n);
        println!("  last {}", last.0);
        if n == end {
            break;
        }
    }
    println!("  end {}", last.0);
}

// The guard sees the part before it is bound.
#[unsafe(no_mangle)]
#[inline(never)]
fn k_guard(n: u32) {
    match hit(n) {
        Some(h) if h.at[0] > 4.0 => show(&h.name),
        Some(mut h) => {
            h.at[6] = 9.0;
            show(&h);
        }
        None => println!("none"),
    }
}

fn main() {
    for n in black_box(0)..3 {
        m_if(n);
    }
    m_loop(black_box(4));
    for n in black_box(0)..3 {
        println!("{:?} {}", m_try(n), m_match(n));
    }
    m_two(black_box(1));
    k_whole(black_box(7));
    k_assigned(black_box(6));
    for n in black_box(3)..6 {
        k_guard(n);
    }
}
