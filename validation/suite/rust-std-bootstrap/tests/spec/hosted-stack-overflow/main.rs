//! A thread's stack ends in a page that cannot be touched. The library's handler
//! knows a fault there for an overflow, reports it and aborts the process. Every
//! page of a large frame has to be touched in turn: a frame of 40 pages that
//! starts just above that page would otherwise reach what is below it.
use std::hint::black_box;
use std::os::unix::process::ExitStatusExt;
use std::process::Command;

const PAGE: usize = 4096;

/// Uses the lowest bytes of its frame last.
#[inline(never)]
fn deeper<const BYTES: usize>(depth: usize) -> usize {
    let mut room = [depth as u8; BYTES];
    black_box(&mut room);
    match depth {
        0 => 0,
        _ => deeper::<BYTES>(depth - 1) + usize::from(room[depth % BYTES] == depth as u8),
    }
}

/// Has a frame of some pages only on the way that few calls take.
#[inline(never)]
fn seldom(depth: usize) -> usize {
    if black_box(depth) % 2 == 1 {
        return seldom(depth - 1);
    }
    let mut room = [depth as u8; 2 * PAGE];
    black_box(&mut room);
    match depth {
        0 => 0,
        _ => seldom(depth - 1) + usize::from(room[depth % PAGE] == depth as u8),
    }
}

const WAYS: [(&str, fn(usize) -> usize); 5] = [
    ("part of a page", deeper::<200>),
    ("two pages", deeper::<{ 2 * PAGE }>),
    ("a few bytes more", deeper::<{ 3 * PAGE + 40 }>),
    ("forty pages", deeper::<{ 40 * PAGE }>),
    ("on one way", seldom),
];

fn main() {
    if let Some(way) = std::env::args().nth(1) {
        let run = WAYS[way.parse::<usize>().unwrap()].1;
        // More than any stack holds.
        let thread = std::thread::spawn(move || run(black_box(1 << 40)));
        println!("{:?}", thread.join().is_ok());
        return;
    }
    for (way, (name, run)) in WAYS.into_iter().enumerate() {
        // What fits, runs.
        let fits = std::thread::spawn(move || run(black_box(8)))
            .join()
            .unwrap();
        let child = Command::new(std::env::current_exe().unwrap())
            .arg(way.to_string())
            .output()
            .unwrap();
        let report = String::from_utf8_lossy(&child.stderr);
        println!(
            "{name}: {fits}, {}, aborted {}, nothing else {}",
            report.contains("has overflowed its stack"),
            child.status.signal() == Some(6),
            child.stdout.is_empty(),
        );
    }
}
