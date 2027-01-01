// A name that begins with `\x01` is the symbol's own, without what the platform
// puts before the names of C. On most platforms that is nothing, so both names
// say the same. Apple's has an underscore there.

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
    #[cfg_attr(target_vendor = "apple", link_name = "\x01_verbatim_target_fn")]
    #[cfg_attr(not(target_vendor = "apple"), link_name = "\x01verbatim_target_fn")]
    pub fn via_link_name(x: i32) -> i32;

    #[cfg_attr(target_vendor = "apple", link_name = "\x01_VERBATIM_GLOBAL")]
    #[cfg_attr(not(target_vendor = "apple"), link_name = "\x01VERBATIM_GLOBAL")]
    pub static VIA_LINK_GLOBAL: i32;
}
