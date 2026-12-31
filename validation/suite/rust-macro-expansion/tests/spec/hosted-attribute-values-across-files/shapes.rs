macro_rules! define {
    (
        $(#[doc = $text:literal])*
        $name:ident $order:literal $unset:expr, $enabled:literal $reason:literal
    ) => {
        $(#[doc = $text])*
        #[repr(align(16))]
        pub struct $name;

        #[cfg(target_endian = $order)]
        pub const ORDER: &str = $order;
        #[cfg(target_endian = $unset)]
        pub const ORDER: &str = "not this one";

        #[cfg($enabled)]
        pub const SIDES: u32 = 4;
        #[cfg(not($enabled))]
        pub const SIDES: u32 = 0;

        #[allow(unused_variables, reason = $reason)]
        pub fn area(width: u32, height: u32) -> u32 {
            let counted = 1;
            width * height
        }
    };
}

with_settings!(define);
