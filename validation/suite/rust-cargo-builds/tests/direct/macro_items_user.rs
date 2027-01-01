//! `unreachable_pub` is about the `pub` of an item. The crate that wrote the
//! item is the one that can change it.
//! The same goes for an unsafe operation in an unsafe function.
#![deny(unreachable_pub, unsafe_op_in_unsafe_fn)]

mod parts {
    // The macro writes the whole function.
    #[derive(macro_items::Registered, macro_items::Counted)]
    pub(crate) struct Part;

    // The macro writes the end of this function: its braces.
    #[macro_items::traced]
    pub fn size() -> u32 {
        4
    }

    // This program writes every token of this one.
    #[cfg(own_item)]
    macro_items::unchanged! {
        pub fn weight() -> u32 {
            7
        }
    }

    // And of this call.
    #[cfg(own_call)]
    macro_items::unchanged! {
        impl Part {
            pub(crate) unsafe fn twice() -> u32 {
                2 * Part::count()
            }
        }
    }
}

fn main() {
    let _part = parts::Part;
    println!("{} {}", parts::registrations(), parts::size());
    println!("{}", unsafe { parts::Part::count() });
}
