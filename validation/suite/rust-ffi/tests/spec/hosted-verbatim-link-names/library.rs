// LLVM's leading `\x01` literal-symbol marker is stripped on platforms without
// a C symbol prefix so foreign `#[link_name]` bindings and `#[export_name]`
// definitions match unprefixed C/Rust symbols across crate boundaries.

#[unsafe(no_mangle)]
pub extern "C" fn verbatim_target_fn(x: i32) -> i32 {
    x * 3 + 1
}

#[unsafe(export_name = "\x01verbatim_exported_fn")]
pub extern "C" fn exported_impl(x: i32) -> i32 {
    x + 100
}

#[unsafe(no_mangle)]
pub static VERBATIM_GLOBAL: i32 = 17;

unsafe extern "C" {
    #[link_name = "\x01verbatim_target_fn"]
    pub fn via_link_name(x: i32) -> i32;

    #[link_name = "\x01VERBATIM_GLOBAL"]
    pub static VIA_LINK_GLOBAL: i32;
}
