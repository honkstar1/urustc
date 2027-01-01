//! A computation saved by one process and continued by another. Each part
//! runs in a process of its own, because the private stack and the image
//! heap are the whole process's.

use super::{Resume, Snapshot, Unusable, run};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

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

/// Builds state on the stack and the heap, saves it and checks it on both
/// sides of the checkpoint.
fn computation() -> i32 {
    run(|guest| {
        // Everything the checkpoint keeps is made here, in the image range.
        let file = PathBuf::from(std::env::var_os(FILE).unwrap());
        let mut names = HashMap::new();
        let boxes: Vec<Box<u64>> = (0..100_000).map(Box::new).collect();
        let large = vec![7_u8; 20 << 20];
        for i in 0..10_000_u64 {
            names.insert(format!("name{i}"), i);
        }
        let borrowed: Vec<&u64> = boxes.iter().map(|b| &**b).collect();
        let on_stack = std::hint::black_box([3_u64; 5000]);
        let floating = std::hint::black_box(1.5_f64);
        let recursion = deep(300);
        let resumed = guest.checkpoint(&file, b"the key");
        let intact = borrowed.iter().copied().sum::<u64>() == 99_999 * 100_000 / 2
            && names.len() == 10_000
            && names["name77"] == 77
            && large.iter().all(|&b| b == 7)
            && on_stack.iter().sum::<u64>() == 15_000
            && floating * 2.0 == 3.0
            && recursion == deep(300);
        match resumed {
            _ if !intact => 1,
            Resume::Saved(Ok(saved)) => {
                println!(
                    "saved {} of {} bytes",
                    saved.written_bytes, saved.file_bytes
                );
                0
            }
            Resume::Saved(Err(Unusable(reason))) => {
                println!("not saved: {reason}");
                2
            }
            Resume::Restored(input) => {
                let more: Vec<u64> = (0..50_000).collect();
                let grown = deep(2000);
                let fine = input == b"per unit" && more.len() == 50_000 && grown == 2001 * 2000 / 2;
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
            let cut = std::fs::read(&file).unwrap();
            std::fs::write(&file, &cut[..cut.len() - 1]).unwrap();
            assert_ne!(child("restore", &file), RESTORED);
            std::fs::remove_file(&file).unwrap();
        }
    }
}
