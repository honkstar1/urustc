unsafe extern "C" {
    #[link_name = "\x01verbatim_exported_fn"]
    fn call_exported(x: i32) -> i32;
}

#[cfg(duplicate_verbatim)]
mod collision {
    #[unsafe(export_name = "dup_verbatim_sym")]
    pub extern "C" fn first() -> i32 {
        1
    }

    #[unsafe(export_name = "\x01dup_verbatim_sym")]
    pub extern "C" fn second() -> i32 {
        2
    }
}

fn main() {
    let a = unsafe { library::via_link_name(5) };
    let b = unsafe { call_exported(23) };
    let c = unsafe { library::VIA_LINK_GLOBAL };
    println!("{a} {b} {c}");
}
