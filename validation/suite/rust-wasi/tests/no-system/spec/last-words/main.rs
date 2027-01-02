//! A panic calls the hook, which has to find a way out, and ends in a trap.

#[repr(C)]
struct Part {
    at: *const u8,
    length: usize,
}

#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    fn fd_write(file: u32, parts: *const Part, count: usize, written: *mut usize) -> u16;
}

fn say(text: &str) {
    let part = Part {
        at: text.as_ptr(),
        length: text.len(),
    };
    unsafe { fd_write(1, &part, 1, &mut 0) };
}

struct Loud;

impl Drop for Loud {
    fn drop(&mut self) {
        say("never\n");
    }
}

#[unsafe(no_mangle)]
extern "C" fn _start() {
    std::panic::set_hook(Box::new(|why| {
        let line = why.location().map_or(0, |at| at.line());
        say(&format!("{} in line {line}\n", why.payload_as_str().unwrap_or("?")));
    }));
    let _loud = Loud;
    let caught = std::panic::catch_unwind(|| [1, 2, 3][std::hint::black_box(5)]);
    say(&format!("caught {caught:?}\n"));
}

fn main() {}
