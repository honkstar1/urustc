//! Assembly with the lanes of 512-bit registers, with `bf16` numbers and
//! with the tiles of AMX. The bytes are read, not run.
#![cfg(target_arch = "x86_64")]
use std::arch::global_asm;

/// Puts every instruction after its length, to be read as data.
macro_rules! encodings {
    ($($instruction:literal)*) => {
        global_asm!(
            ".globl encoded",
            "encoded:",
            $(".byte 3f - 2f", concat!("2: ", $instruction), "3:",)*
            options(raw)
        );
        const INSTRUCTIONS: &[&str] = &[$($instruction),*];
    };
}

encodings! {
    // The name has the lane's element and number of elements. A lane has
    // 128 or 256 bits, the other register more.
    "vinsertf32x4 zmm1, zmm2, xmm3, 2"
    "vinserti32x4 ymm17{k1}{z}, ymm29, xmmword ptr [rdi + 48], 1"
    "vinsertf64x2 zmm1{k3}, zmm2, xmmword ptr [r15 + 4*rcx + 5], 0"
    "vinserti64x2 ymm1, ymm2, xmm3, 1"
    "vinsertf32x8 zmm1, zmm2, ymm3, 1"
    "vinserti32x8 zmm1, zmm2, ymmword ptr [rdi + 96], 1"
    "vinsertf64x4 zmm1, zmm2, ymm30, 1"
    "vinserti64x4 zmm1, zmm2, ymm3, 1"
    "vextractf32x4 xmm19{k2}{z}, zmm22, 3"
    "vextracti32x4 xmmword ptr [rsi - 16], ymm2, 1"
    "vextractf64x2 xmmword ptr [rsi + 3]{k7}, zmm2, 1"
    "vextracti64x2 xmm3, ymm2, 1"
    "vextractf32x8 ymm3, zmm2, 1"
    "vextracti32x8 ymmword ptr [rsi - 32], zmm2, 1"
    "vextracti64x4 ymm19, zmm22, 1"
    // Two registers of `f32` become one of `bf16`, or one becomes a half.
    "vcvtne2ps2bf16 zmm1, zmm2, zmmword ptr [rdi + 64]"
    "vcvtneps2bf16 ymm1{k1}, zmm2"
    "vcvtneps2bf16 ymm1, dword ptr [rdi + 4]{1to16}"
    "vdpbf16ps xmm1, xmm2, xmm3"
    "vdpbf16ps zmm1{k1}{z}, zmm2, dword ptr [rdi]{1to16}"
    // 64 bytes say what shapes the tiles have.
    "ldtilecfg [rax]"
    "sttilecfg [rsp - 64]"
    "tilezero tmm7"
    // The index register is the distance of the rows. Without one there
    // still is a byte for it.
    "tileloadd tmm4, [r8 + r9]"
    "tileloadd tmm1, [rbp]"
    "tileloaddt1 tmm2, [r15 + rbx - 128]"
    "tilestored [rcx + rdx + 1024], tmm3"
    "tdpbssd tmm0, tmm4, tmm6"
    "tdpbsud tmm7, tmm1, tmm2"
    "tdpbusd tmm3, tmm5, tmm7"
    "tdpbuud tmm1, tmm2, tmm3"
    "tdpbf16ps tmm2, tmm3, tmm4"
    "tilerelease"
}

// A quarter of a register is no half.
#[cfg(lane)]
global_asm!("vextractf32x8 xmm1, zmm2, 1");

// The three tiles have to differ.
#[cfg(same_tile)]
global_asm!("tdpbssd tmm0, tmm1, tmm1");

// The address of a tile's rows has room for an index.
#[cfg(row_address)]
global_asm!("tileloadd tmm1, [rip + 4]");

unsafe extern "C" {
    static encoded: [u8; 1024];
}

fn main() {
    let mut rest = unsafe { &encoded[..] };
    for instruction in INSTRUCTIONS {
        let bytes = &rest[1..=usize::from(rest[0])];
        rest = &rest[1 + bytes.len()..];
        println!("{instruction}: {bytes:02x?}");
    }
}
