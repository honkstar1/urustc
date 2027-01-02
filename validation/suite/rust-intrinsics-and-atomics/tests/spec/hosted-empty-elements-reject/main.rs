//! An element without a size has an alignment.

const ODD: () = {
    let mut none = [0u16; 0];
    let odd = (&raw mut none).cast::<u8>().wrapping_add(1);
    unsafe { odd.cast::<[u16; 0]>().write_bytes(2, usize::MAX) };
};

fn main() {
    ODD
}
