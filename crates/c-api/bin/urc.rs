//! Compiler driver for the installed C and C++ frontend.
#![cfg_attr(not(test), no_main)]

#[cfg(all(windows, target_arch = "x86_64", not(test), not(miri)))]
#[global_allocator]
static HEAP: urc_host::region_heap::Allocator = urc_host::region_heap::Allocator;

#[cfg(not(test))]
include!("compiler_entry.rs");
