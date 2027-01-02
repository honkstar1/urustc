#![deny(warnings)]
#![cfg_attr(limit, recursion_limit = "-1")]
#![recursion_limit = "256"]
#![type_length_limit = "2000000"]
#![cfg_attr(not(formed), allow(ill_formed_attribute_input))]
//! What stands after an attribute's name, and an attribute that repeats.

// No argument, once.
#[cold]
#[track_caller]
fn line() -> u32 {
    std::panic::Location::caller().line()
}

#[expect(unused_attributes)]
#[no_mangle]
#[no_mangle]
extern "C" fn exported_twice() -> u8 {
    7
}

// These are read as if nothing were there.
#[inline = "always"]
fn hinted() -> u8 {
    1
}

#[expect(unused_attributes)]
#[target_feature()]
fn plain() -> u8 {
    2
}

#[expect(invalid_macro_export_arguments)]
#[macro_export(global)]
macro_rules! three {
    () => {
        3
    };
}

mod macros {
    #[macro_export(local_inner_macros)]
    #[collapse_debuginfo(external)]
    macro_rules! four {
        () => {
            three!() + 1
        };
    }
}

#[used]
static KEPT: u8 = 5;

#[cfg(word)]
#[cold(x)]
fn word() {}

#[cfg(value)]
#[track_caller = "x"]
fn value() {}

#[cfg(kind)]
#[crate_type = "cbin"]
struct Kind;

#[cfg(marked)]
#[automatically_derived()]
impl Clone for Marked {
    fn clone(&self) -> Marked {
        Marked
    }
}

#[cfg(marked)]
struct Marked;

#[cfg(repeated)]
#[no_mangle]
#[no_mangle]
extern "C" fn repeated() {}

#[cfg(export)]
#[macro_export(everywhere)]
macro_rules! export {
    () => {};
}

#[cfg(collapsed)]
#[collapse_debuginfo(maybe)]
macro_rules! collapsed {
    () => {};
}

#[cfg(listed)]
#[collapse_debuginfo(yes, no)]
macro_rules! listed {
    () => {};
}

#[cfg(collapsed_twice)]
#[collapse_debuginfo(yes)]
#[collapse_debuginfo(no)]
macro_rules! collapsed_twice {
    () => {};
}

#[cfg(module)]
#[macro_use(three)]
mod module {}

#[cfg(subsystem)]
#[windows_subsystem = "terminal"]
mod subsystem {}

#[cfg(called)]
#[inline(always, never)]
fn called() {}

#[cfg(allocator)]
#[global_allocator(system)]
static ALLOCATOR: std::alloc::System = std::alloc::System;

fn main() {
    println!("{} {}", line() > 100, exported_twice());
    println!("{} {}", hinted(), plain());
    println!("{} {} {}", three!(), four!(), unsafe {
        std::ptr::read_volatile(&KEPT)
    });
    println!("{} {}", [1, 2].len(), format!("{}", 6));
}
