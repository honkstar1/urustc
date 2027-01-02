//! A program for a host that starts it by the name `_start`.

#[repr(C)]
struct Part {
    at: *const u8,
    length: usize,
}

#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    fn fd_write(file: u32, parts: *const Part, count: usize, written: *mut usize) -> u16;
}

#[unsafe(no_mangle)]
extern "C" fn _start() {
    main();
}

fn main() {
    let text = format!("{} {}\n", shapes::area(2.5, 3.0), shapes::digits(20));
    let part = Part {
        at: text.as_ptr(),
        length: text.len(),
    };
    unsafe { fd_write(1, &part, 1, &mut 0) };
}
