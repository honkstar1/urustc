//! A module for a host of which nothing is known. `std` says what it lacks, and the
//! crates bring the allocator, the copies of memory and the mathematics themselves.
//! The program imports the one function that it prints with.

use std::alloc::{Layout, alloc, dealloc, realloc};
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Arguments;
use std::hint::black_box;
use std::io::{Read, Write};
use std::sync::{Mutex, mpsc};
use std::{env, fs, net, process, ptr, thread};

#[repr(C)]
struct Part {
    at: *const u8,
    length: usize,
}

#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    fn fd_write(file: u32, parts: *const Part, count: usize, written: *mut usize) -> u16;
}

fn say(text: Arguments<'_>) {
    let text = format!("{text}\n");
    let part = Part {
        at: text.as_ptr(),
        length: text.len(),
    };
    let mut written = 0;
    let status = unsafe { fd_write(1, &part, 1, &mut written) };
    assert_eq!((status, written), (0, text.len()));
}

macro_rules! say {
    ($($part:tt)*) => { say(format_args!($($part)*)) };
}

/// What this host starts. Another one may call `main`.
#[unsafe(no_mangle)]
extern "C" fn _start() {
    main();
}

fn target() {
    let known = [
        cfg!(target_os = "unknown"),
        cfg!(target_env = ""),
        cfg!(target_family = "wasm"),
        cfg!(unix),
        cfg!(target_feature = "crt-static"),
    ];
    say!("{known:?} {:?} {:?}", env::consts::OS, env::consts::ARCH);
    say!("{:?} {}", env::consts::EXE_SUFFIX, usize::BITS);
}

fn what_is_missing() {
    println!("nobody reads this");
    say!("{:?}", std::io::stdout().write(b"nor this").ok());
    say!("{:?}", std::io::stdin().read(&mut [0; 4]).ok());
    say!("{} {:?}", env::args().count(), env::var("PATH"));
    say!("{:?}", fs::read("notes.txt").map_err(|why| why.kind()));
    say!("{:?}", env::current_dir().map_err(|why| why.kind()));
    let connected = net::TcpStream::connect("127.0.0.1:80");
    say!("{:?}", connected.map(drop).map_err(|why| why.kind()));
    let started = process::Command::new("ls").status();
    say!("{:?}", started.map(drop).map_err(|why| why.kind()));
    let started = thread::Builder::new().spawn(|| 1);
    say!("{:?}", started.map(drop).map_err(|why| why.kind()));
    let threads = thread::available_parallelism();
    say!("{:?}", threads.map_err(|why| why.kind()));
}

fn one_thread() {
    thread_local!(static SEEN: Cell<u32> = const { Cell::new(4) });
    SEEN.set(SEEN.get() + 1);
    let shared = Mutex::new(vec![SEEN.get()]);
    shared.lock().unwrap().push(6);
    let (sender, receiver) = mpsc::channel();
    for n in shared.into_inner().unwrap() {
        sender.send(n * 2).unwrap();
    }
    drop(sender);
    let words: HashMap<u32, String> = receiver.iter().map(|n| (n, n.to_string())).collect();
    say!("{:?} {:?} {}", words.get(&10), words.get(&12), words.len());
}

/// Blocks of many sizes and alignments stay apart, move and come back.
fn memory() {
    let pages = core::arch::wasm32::memory_size::<0>();
    let mut blocks = Vec::new();
    for n in 1..=400_usize {
        let layout = Layout::from_size_align(n * 7, 1 << (n % 10)).unwrap();
        let at = unsafe { alloc(layout) };
        assert!(at as usize % layout.align() == 0);
        unsafe { ptr::write_bytes(at, n as u8, layout.size()) };
        blocks.push((at, layout, n as u8));
    }
    for (at, layout, _) in &mut blocks {
        if layout.size() % 3 == 0 {
            let larger = layout.size() * 5;
            *at = unsafe { realloc(*at, *layout, larger) };
            let old = layout.size();
            *layout = Layout::from_size_align(larger, layout.align()).unwrap();
            unsafe { ptr::copy(*at, at.add(larger - old), old) };
        }
    }
    let mut sum = 0_u64;
    for (at, layout, value) in blocks {
        let bytes = unsafe { std::slice::from_raw_parts(at, layout.size()) };
        assert!(bytes[0] == value && bytes[layout.size() - 1] == value);
        sum += bytes.len() as u64;
        unsafe { dealloc(at, layout) };
    }
    let large = vec![3_u8; 5 << 20];
    let grown = core::arch::wasm32::memory_size::<0>() > pages;
    say!("{sum} {} {grown}", large.iter().map(|&n| u64::from(n)).sum::<u64>());
}

fn copies() {
    let mut bytes: Vec<u8> = (0..=255).cycle().take(1000).collect();
    for (from, to, length) in [(0, 3, 900), (40, 2, 901), (7, 7, 20), (500, 100, 0)] {
        bytes.copy_within(black_box(from)..from + length, black_box(to));
    }
    let sum = bytes.iter().fold(7_u32, |sum, &n| sum.wrapping_mul(31) + u32::from(n));
    let mut other = bytes.clone();
    other[black_box(999)] ^= 1;
    say!("{sum} {:?} {}", bytes.cmp(&other), bytes[..999] == other[..999]);
}

fn mathematics() {
    let x = black_box(0.7_f64);
    say!("{} {} {}", x.sin(), x.exp(), x.powf(2.5));
    say!("{} {} {}", x.ln(), x.atan2(3.0), x.cbrt());
    let y = black_box(1.3_f32);
    say!("{} {} {}", y.tan(), y.log10(), y.hypot(2.0));
    say!("{} {}", x.mul_add(3.0, 0.1), black_box(7.5_f64) % 2.0);
    let wide = black_box(u128::MAX - 5);
    say!("{} {}", wide / 1_000_000_007, (wide as f64) as u64);
}

fn main() {
    target();
    what_is_missing();
    one_thread();
    memory();
    copies();
    mathematics();
}
