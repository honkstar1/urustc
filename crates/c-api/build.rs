//! On 64-bit Windows the compiler is loaded at one address in every process:
//! a saved computation holds pointers into it.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let target = |name: &str| std::env::var(name).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ARCH") == "x86_64" {
        let option = match target("CARGO_CFG_TARGET_ENV").as_str() {
            "gnu" => "-Wl,--disable-dynamicbase",
            _ => "/DYNAMICBASE:NO",
        };
        println!("cargo::rustc-link-arg-bin=urc={option}");
    }
}
