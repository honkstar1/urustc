//! Imports the functions of the other module.

#[repr(C)]
struct Part {
    at: *const u8,
    length: usize,
}

#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    fn fd_write(file: u32, parts: *const Part, count: usize, written: *mut usize) -> u16;
}

/// An address in the other module's memory.
#[repr(transparent)]
#[derive(Clone, Copy)]
struct There(u32);

#[link(wasm_import_module = "pair")]
unsafe extern "C" {
    safe fn starts() -> u32;
    safe fn starts_twice() -> u32;
    #[link_name = "make room"]
    safe fn room(size: u32) -> There;
    safe fn put(at: There, byte: u8);
    safe fn sum(at: There, length: u32) -> u64;
    safe fn rests() -> bool;
}

#[unsafe(no_mangle)]
extern "C" fn _start() {
    let counts = [starts(), starts(), starts_twice()];
    let text = b"another memory";
    let at = room(text.len() as u32);
    for (n, &byte) in (0..).zip(text) {
        put(There(at.0 + n), byte);
    }
    let text = format!("{counts:?} {} {}\n", sum(at, text.len() as u32), rests());
    let part = Part {
        at: text.as_ptr(),
        length: text.len(),
    };
    unsafe { fd_write(1, &part, 1, &mut 0) };
}

fn main() {}
