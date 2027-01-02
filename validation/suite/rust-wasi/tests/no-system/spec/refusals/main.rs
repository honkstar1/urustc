//! Each `cfg` has one mistake.

// Nobody defines it, and no `wasm_import_module` says that the host does.
#[cfg(nowhere)]
unsafe extern "C" {
    fn nowhere(n: u32) -> u32;
}

// There is no C library.
#[cfg(c_library)]
unsafe extern "C" {
    fn malloc(size: usize) -> *mut u8;
}

#[cfg(wasi)]
use std::os::wasi::io::AsRawFd;

#[cfg(assembly)]
fn assembly() {
    unsafe { std::arch::asm!("nop") }
}

fn main() {
    #[cfg(nowhere)]
    unsafe {
        nowhere(1);
    }
    #[cfg(c_library)]
    unsafe {
        malloc(1);
    }
}
