//! A computation saved by one process and continued by another. Each part
//! runs in a process of its own, because the private stack and the image
//! heap are the whole process's.

use super::{Resume, Snapshot, Unusable, run};
use crate::process_abi::Standard;
use std::collections::HashMap;
use std::ffi::c_void;
use std::hash::{BuildHasherDefault, DefaultHasher};
use std::path::PathBuf;
use std::process::Command;

unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn VirtualQuery(address: *const c_void, info: *mut [u64; 6], length: usize) -> usize;
}

const ROLE: &str = "URC_SNAPSHOT_ROLE";
const FILE: &str = "URC_SNAPSHOT_FILE";
const TEST: &str = "snapshot::tests::a_computation_continues_in_another_process";
const RESTORED: i32 = 42;

fn child(role: &str, file: &PathBuf) -> i32 {
    let status = Command::new(std::env::current_exe().unwrap())
        .args([TEST, "--exact", "--nocapture", "--test-threads=1"])
        .env(ROLE, role)
        .env(FILE, file)
        .status()
        .unwrap();
    status.code().unwrap_or(-1)
}

/// Recurses deeply enough to make the private stack grow.
fn deep(depth: u32) -> u64 {
    let frame = std::hint::black_box([u64::from(depth); 128]);
    if depth == 0 {
        0
    } else {
        deep(depth - 1) + frame[127]
    }
}

/// An address in a system library, which means nothing to another process.
fn library() -> usize {
    let name: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
    // SAFETY: the name is terminated.
    unsafe { GetModuleHandleW(name.as_ptr()) as usize }
}

/// Whether the page at `address` only can be read.
fn only_readable(address: &u8) -> bool {
    let mut info = [0_u64; 6];
    // SAFETY: the system fills the record, whose protection is at byte 36.
    unsafe { VirtualQuery(std::ptr::from_ref(address).cast(), &raw mut info, 48) };
    info[4] >> 32 == 2
}

/// Builds state on the stack and the heap, saves it and checks it on both
/// sides of the checkpoint.
fn computation() -> i32 {
    run(|guest| {
        // Everything the checkpoint keeps is made here, in the image range.
        let file = PathBuf::from(std::env::var_os(FILE).unwrap());
        let mut names = HashMap::<_, _, BuildHasherDefault<DefaultHasher>>::default();
        let boxes: Vec<Box<u64>> = (0..100_000).map(Box::new).collect();
        let mut large = vec![7_u8; 20 << 20];
        let free = vec![8_u8; 20 << 20];
        let behind = Box::new([9_u8; 4096]);
        for i in 0..10_000_u64 {
            names.insert(format!("name{i}"), i);
        }
        let borrowed: Vec<&u64> = boxes.iter().map(|b| &**b).collect();
        let on_stack = std::hint::black_box([3_u64; 5000]);
        let floating = std::hint::black_box(1.5_f64);
        let recursion = deep(300);
        let output = std::hint::black_box(Box::new(Standard::Output.file() as usize));
        let left_over = std::hint::black_box(Box::new(library()));
        drop(free);
        let resumed = guest.checkpoint(&file, b"the key");
        let intact = borrowed.iter().copied().sum::<u64>() == 99_999 * 100_000 / 2
            && names.len() == 10_000
            && names["name77"] == 77
            && large.iter().all(|&b| b == 7)
            && on_stack.iter().sum::<u64>() == 15_000
            && floating * 2.0 == 3.0
            && recursion == deep(300)
            && *std::hint::black_box(output) == Standard::Output.file() as usize;
        let left_over = *std::hint::black_box(left_over);
        match resumed {
            _ if !intact => 1,
            Resume::Saved(Ok(_)) if left_over != library() => 4,
            Resume::Saved(Ok(saved)) => {
                println!("saved {} bytes", saved.file_bytes);
                0
            }
            Resume::Saved(Err(Unusable(reason))) => {
                println!("not saved: {reason}");
                2
            }
            Resume::Restored(input) => {
                let more: Vec<u64> = (0..50_000).collect();
                let grown = deep(2000);
                // The loaded pages become writable where they are written,
                // by the program or by the system on its behalf.
                let middle = 10 << 20;
                let shared = only_readable(&large[middle]);
                large[middle] = 5;
                let own = !only_readable(&large[middle]) && only_readable(&large[middle / 2]);
                let read = std::fs::read(&file).unwrap();
                let written = shared
                    && own
                    && large.iter().map(|&b| u64::from(b)).sum::<u64>() == (7 * (20 << 20)) - 2
                    && read.starts_with(b"urcheap")
                    && behind.iter().all(|&b| b == 9);
                let fine = written
                    && input == b"per unit"
                    && more.len() == 50_000
                    && grown == 2001 * 2000 / 2
                    && left_over == 0;
                if fine { RESTORED } else { 3 }
            }
        }
    })
    .unwrap()
}

#[test]
#[cfg_attr(miri, ignore = "Miri has no fixed addresses or stack switching")]
fn a_computation_continues_in_another_process() {
    let file = std::env::var_os(FILE).map(PathBuf::from);
    match std::env::var(ROLE).as_deref() {
        Ok("save") => std::process::exit(computation()),
        Ok("unusable") => {
            let snapshot = Snapshot::open(&file.unwrap()).unwrap();
            std::process::exit(i32::from(snapshot.resume(b"per unit").is_ok()));
        }
        Ok("restore") => {
            let file = file.unwrap();
            let snapshot = Snapshot::open(&file).unwrap();
            assert_eq!(snapshot.info(), b"the key");
            match snapshot.resume(b"per unit") {
                Ok(status) => std::process::exit(status),
                Err(reason) => panic!("unusable: {reason}"),
            }
        }
        _ => {
            let file =
                std::env::temp_dir().join(format!("urc-snapshot-test-{}.bin", std::process::id()));
            assert_eq!(child("save", &file), 0);
            assert_eq!(child("restore", &file), RESTORED);
            let first = std::fs::read(&file).unwrap();
            assert_eq!(child("save", &file), 0);
            let second = std::fs::read(&file).unwrap();
            assert_eq!(first.len(), second.len());
            let pairs = first.chunks(8).zip(second.chunks(8)).enumerate();
            let differing: Vec<_> = pairs.filter(|(_, (a, b))| a != b).take(20).collect();
            assert!(differing.is_empty(), "two files differ: {differing:x?}");
            // A file cut off, one whose end never reached the disk, one not
            // finished, which has no header yet, and ones whose header points
            // elsewhere are refused before they are used.
            let refused = |bytes: &[u8]| {
                std::fs::write(&file, bytes).unwrap();
                Snapshot::open(&file).is_err() || child("unusable", &file) == 0
            };
            assert!(refused(&first[..first.len() - 1]));
            let mut blank = first.clone();
            blank[first.len() / 2..].fill(0);
            assert!(refused(&blank));
            let mut unfinished = first.clone();
            unfinished[..1 << 16].fill(0);
            assert!(refused(&unfinished));
            for word in 5..15 {
                let mut moved = first.clone();
                moved[word * 8 + 1] ^= 0x10;
                assert!(refused(&moved), "word {word}");
            }
            std::fs::remove_file(&file).unwrap();
        }
    }
}
