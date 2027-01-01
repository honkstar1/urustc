//! MD5 (RFC 1321), for decorated names above the length limit.

/// The integer parts of 2^32 times |sin(i + 1)|, as RFC 1321 lists them.
const kSines: [u32; 64] = [
    0xd76a_a478,
    0xe8c7_b756,
    0x2420_70db,
    0xc1bd_ceee,
    0xf57c_0faf,
    0x4787_c62a,
    0xa830_4613,
    0xfd46_9501,
    0x6980_98d8,
    0x8b44_f7af,
    0xffff_5bb1,
    0x895c_d7be,
    0x6b90_1122,
    0xfd98_7193,
    0xa679_438e,
    0x49b4_0821,
    0xf61e_2562,
    0xc040_b340,
    0x265e_5a51,
    0xe9b6_c7aa,
    0xd62f_105d,
    0x0244_1453,
    0xd8a1_e681,
    0xe7d3_fbc8,
    0x21e1_cde6,
    0xc337_07d6,
    0xf4d5_0d87,
    0x455a_14ed,
    0xa9e3_e905,
    0xfcef_a3f8,
    0x676f_02d9,
    0x8d2a_4c8a,
    0xfffa_3942,
    0x8771_f681,
    0x6d9d_6122,
    0xfde5_380c,
    0xa4be_ea44,
    0x4bde_cfa9,
    0xf6bb_4b60,
    0xbebf_bc70,
    0x289b_7ec6,
    0xeaa1_27fa,
    0xd4ef_3085,
    0x0488_1d05,
    0xd9d4_d039,
    0xe6db_99e5,
    0x1fa2_7cf8,
    0xc4ac_5665,
    0xf429_2244,
    0x432a_ff97,
    0xab94_23a7,
    0xfc93_a039,
    0x655b_59c3,
    0x8f0c_cc92,
    0xffef_f47d,
    0x8584_5dd1,
    0x6fa8_7e4f,
    0xfe2c_e6e0,
    0xa301_4314,
    0x4e08_11a1,
    0xf753_7e82,
    0xbd3a_f235,
    0x2ad7_d2bb,
    0xeb86_d391,
];

/// One of the four rounds of 16 steps: `mix` combines the words of the state,
/// and step `i` takes the word `(step * i + first) % 16` of the block.
#[inline(always)]
fn round(
    state: &mut [u32; 4],
    words: &[u32; 16],
    sines: &[u32],
    (step, first): (usize, usize),
    shifts: [u32; 4],
    mix: impl Fn(u32, u32, u32) -> u32,
) {
    let [mut a, mut b, mut c, mut d] = *state;
    for i in 0..16 {
        let sum = a
            .wrapping_add(mix(b, c, d))
            .wrapping_add(sines[i])
            .wrapping_add(words[(step * i + first) % 16]);
        (a, d, c, b) = (d, c, b, b.wrapping_add(sum.rotate_left(shifts[i % 4])));
    }
    *state = [a, b, c, d];
}

fn compress(total: &mut [u32; 4], block: &[u8; 64]) {
    let mut words = [0u32; 16];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks().0) {
        *word = u32::from_le_bytes(*bytes);
    }
    let mut state = *total;
    let s = &mut state;
    round(
        s,
        &words,
        &kSines[..16],
        (1, 0),
        [7, 12, 17, 22],
        |b, c, d| (b & c) | (!b & d),
    );
    round(
        s,
        &words,
        &kSines[16..32],
        (5, 1),
        [5, 9, 14, 20],
        |b, c, d| (d & b) | (!d & c),
    );
    round(
        s,
        &words,
        &kSines[32..48],
        (3, 5),
        [4, 11, 16, 23],
        |b, c, d| b ^ c ^ d,
    );
    round(
        s,
        &words,
        &kSines[48..],
        (7, 0),
        [6, 10, 15, 21],
        |b, c, d| c ^ (b | !d),
    );
    for (total, value) in total.iter_mut().zip(state) {
        *total = total.wrapping_add(value);
    }
}

pub fn digest(message: &[u8]) -> [u8; 16] {
    let mut state: [u32; 4] = [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    let (blocks, rest) = message.as_chunks::<64>();
    for block in blocks {
        compress(&mut state, block);
    }
    // The rest, a bit 1, zeros and the length in bits fill one or two blocks.
    let mut tail = [0u8; 128];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] = 0x80;
    let end = if rest.len() < 56 { 64 } else { 128 };
    tail[end - 8..end].copy_from_slice(&(message.len() as u64).wrapping_mul(8).to_le_bytes());
    for block in tail[..end].as_chunks::<64>().0 {
        compress(&mut state, block);
    }
    let mut out = [0u8; 16];
    for (bytes, word) in out.as_chunks_mut().0.iter_mut().zip(state) {
        *bytes = word.to_le_bytes();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::digest;

    fn hexadecimal(message: &[u8]) -> String {
        digest(message)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    #[test]
    fn known_digests() {
        assert_eq!(hexadecimal(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hexadecimal(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        // One byte below, at and above what leaves room for the length.
        assert_eq!(hexadecimal(&[b'a'; 55]), "ef1772b6dff9a122358552954ad0df65");
        assert_eq!(hexadecimal(&[b'a'; 56]), "3b0c8ac703f828b04c6c197006d17218");
        assert_eq!(
            hexadecimal(&[b'a'; 200]),
            "887f30b43b2867f4a9accceee7d16e6c"
        );
    }
}
