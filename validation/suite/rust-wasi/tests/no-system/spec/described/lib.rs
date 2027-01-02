//! Functions as `wasm-bindgen` has them for the types that a program converts. Its
//! interpreter runs them up to the call of `describe`, and knows few instructions.

#[link(wasm_import_module = "host")]
unsafe extern "C" {
    fn inform(number: u32);
    fn describe(function: *const (), parts: *const ()) -> *const u32;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn of_words(a: u32, b: u32) -> u32 {
    unsafe {
        inform(1);
        *describe(of_words as *const (), (&raw const *&(a, b)).cast())
    }
}

/// Eight bytes may be stored, but not loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn of_numbers(a: f64, b: u64, c: u32) -> u32 {
    unsafe {
        inform(2);
        *describe(of_numbers as *const (), (&raw const *&(a, b, c)).cast())
    }
}
