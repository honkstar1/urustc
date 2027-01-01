//! The instructions that only AVX-512 has, or only it encodes this way.

use super::{EvexForm, VexForm, VexLayout as L};

/// A form with its `[opcode, map, pp, w]`, the vector lengths it has (1, 2
/// and 4 for 128, 256 and 512 bits), its memory operand's bits where they are
/// not the vector's, its element's bits, and whether it takes a mask (1),
/// zeroes by it (2) and broadcasts an element of memory (4).
const fn form(
    mnemonic: &'static [u8],
    layout: L,
    [opcode, map, pp, w]: [u8; 4],
    (lengths, memory_bits): (u8, u16),
    (element_bits, flags): (u8, u8),
) -> EvexForm {
    EvexForm {
        form: VexForm {
            mnemonic,
            layout,
            opcode,
            map,
            pp,
            w,
            lengths,
            memory_bits,
            immediate_opcode: 0,
            group: 0,
        },
        element_bits,
        flags,
    }
}

/// A rotation or shift by an immediate, which ModRM.reg names with `group`, or
/// by a register with `opcode`.
const fn shift(
    mnemonic: &'static [u8],
    (opcode, immediate, group, w): (u8, u8, u8, u8),
) -> EvexForm {
    let bits = if w != 0 { 64 } else { 32 };
    let mut shift = form(mnemonic, L::Shift, [opcode, 1, 1, w], (7, 0), (bits, 7));
    shift.form.immediate_opcode = immediate;
    shift.form.group = group;
    shift
}

/// A conversion that keeps the lowest of `parts` parts of each element.
const fn truncate(mnemonic: &'static [u8], opcode: u8, parts: u8) -> EvexForm {
    let mut form = form(mnemonic, L::Truncate, [opcode, 2, 2, 0], (7, 0), (0, 3));
    form.form.group = parts;
    form
}

const S: (u8, u8) = (32, 7);
const D: (u8, u8) = (64, 7);
const ALL: (u8, u16) = (7, 0);
/// Not for 128 bits.
const WIDE: (u8, u16) = (6, 0);

static WIDE_FORMS: &[EvexForm] = &[
    // Permutations and blends.
    form(b"vpermi2b", L::Nds, [0x75, 2, 1, 0], ALL, (8, 3)),
    form(b"vpermi2w", L::Nds, [0x75, 2, 1, 1], ALL, (16, 3)),
    form(b"vpermi2ps", L::Nds, [0x77, 2, 1, 0], ALL, S),
    form(b"vpermi2pd", L::Nds, [0x77, 2, 1, 1], ALL, D),
    form(b"vpermt2b", L::Nds, [0x7d, 2, 1, 0], ALL, (8, 3)),
    form(b"vpermt2w", L::Nds, [0x7d, 2, 1, 1], ALL, (16, 3)),
    form(b"vpermt2d", L::Nds, [0x7e, 2, 1, 0], ALL, S),
    form(b"vpermt2q", L::Nds, [0x7e, 2, 1, 1], ALL, D),
    form(b"vpermt2ps", L::Nds, [0x7f, 2, 1, 0], ALL, S),
    form(b"vpermt2pd", L::Nds, [0x7f, 2, 1, 1], ALL, D),
    form(b"vpermb", L::Nds, [0x8d, 2, 1, 0], ALL, (8, 3)),
    form(b"vpermw", L::Nds, [0x8d, 2, 1, 1], ALL, (16, 3)),
    form(b"vpermq", L::Nds, [0x36, 2, 1, 1], WIDE, D),
    form(b"vpermpd", L::Nds, [0x16, 2, 1, 1], WIDE, D),
    form(b"vpmultishiftqb", L::Nds, [0x83, 2, 1, 1], ALL, D),
    form(b"vblendmps", L::Nds, [0x65, 2, 1, 0], ALL, S),
    form(b"vblendmpd", L::Nds, [0x65, 2, 1, 1], ALL, D),
    form(b"vpblendmb", L::Nds, [0x66, 2, 1, 0], ALL, (8, 3)),
    form(b"vpblendmw", L::Nds, [0x66, 2, 1, 1], ALL, (16, 3)),
    form(b"vpblendmd", L::Nds, [0x64, 2, 1, 0], ALL, S),
    form(b"vpblendmq", L::Nds, [0x64, 2, 1, 1], ALL, D),
    form(b"vshuff32x4", L::NdsImm, [0x23, 3, 1, 0], WIDE, S),
    form(b"vshuff64x2", L::NdsImm, [0x23, 3, 1, 1], WIDE, D),
    form(b"vshufi32x4", L::NdsImm, [0x43, 3, 1, 0], WIDE, S),
    form(b"vshufi64x2", L::NdsImm, [0x43, 3, 1, 1], WIDE, D),
    form(b"valignd", L::NdsImm, [0x03, 3, 1, 0], ALL, S),
    form(b"valignq", L::NdsImm, [0x03, 3, 1, 1], ALL, D),
    form(b"vcompressps", L::Compress, [0x8a, 2, 1, 0], ALL, (32, 3)),
    form(b"vcompresspd", L::Compress, [0x8a, 2, 1, 1], ALL, (64, 3)),
    form(b"vpcompressb", L::Compress, [0x63, 2, 1, 0], ALL, (8, 3)),
    form(b"vpcompressw", L::Compress, [0x63, 2, 1, 1], ALL, (16, 3)),
    form(b"vpcompressd", L::Compress, [0x8b, 2, 1, 0], ALL, (32, 3)),
    form(b"vpcompressq", L::Compress, [0x8b, 2, 1, 1], ALL, (64, 3)),
    form(b"vexpandps", L::Expand, [0x88, 2, 1, 0], ALL, (32, 3)),
    form(b"vexpandpd", L::Expand, [0x88, 2, 1, 1], ALL, (64, 3)),
    form(b"vpexpandb", L::Expand, [0x62, 2, 1, 0], ALL, (8, 3)),
    form(b"vpexpandw", L::Expand, [0x62, 2, 1, 1], ALL, (16, 3)),
    form(b"vpexpandd", L::Expand, [0x89, 2, 1, 0], ALL, (32, 3)),
    form(b"vpexpandq", L::Expand, [0x89, 2, 1, 1], ALL, (64, 3)),
    // Integers.
    form(b"vpmullq", L::Nds, [0x40, 2, 1, 1], ALL, D),
    form(b"vpminsq", L::Nds, [0x39, 2, 1, 1], ALL, D),
    form(b"vpminuq", L::Nds, [0x3b, 2, 1, 1], ALL, D),
    form(b"vpmaxsq", L::Nds, [0x3d, 2, 1, 1], ALL, D),
    form(b"vpmaxuq", L::Nds, [0x3f, 2, 1, 1], ALL, D),
    form(b"vpsravq", L::Nds, [0x46, 2, 1, 1], ALL, D),
    form(b"vpsrlvw", L::Nds, [0x10, 2, 1, 1], ALL, (16, 3)),
    form(b"vpsravw", L::Nds, [0x11, 2, 1, 1], ALL, (16, 3)),
    form(b"vpsllvw", L::Nds, [0x12, 2, 1, 1], ALL, (16, 3)),
    form(b"vprorvd", L::Nds, [0x14, 2, 1, 0], ALL, S),
    form(b"vprorvq", L::Nds, [0x14, 2, 1, 1], ALL, D),
    form(b"vprolvd", L::Nds, [0x15, 2, 1, 0], ALL, S),
    form(b"vprolvq", L::Nds, [0x15, 2, 1, 1], ALL, D),
    shift(b"vprold", (0, 0x72, 1, 0)),
    shift(b"vprolq", (0, 0x72, 1, 1)),
    shift(b"vpsraq", (0xe2, 0x72, 4, 1)),
    form(b"vpshldvw", L::Nds, [0x70, 2, 1, 1], ALL, (16, 3)),
    form(b"vpshldvd", L::Nds, [0x71, 2, 1, 0], ALL, S),
    form(b"vpshldvq", L::Nds, [0x71, 2, 1, 1], ALL, D),
    form(b"vpshrdvw", L::Nds, [0x72, 2, 1, 1], ALL, (16, 3)),
    form(b"vpshrdvd", L::Nds, [0x73, 2, 1, 0], ALL, S),
    form(b"vpshrdvq", L::Nds, [0x73, 2, 1, 1], ALL, D),
    form(b"vpshldw", L::NdsImm, [0x70, 3, 1, 1], ALL, (16, 3)),
    form(b"vpshldd", L::NdsImm, [0x71, 3, 1, 0], ALL, S),
    form(b"vpshldq", L::NdsImm, [0x71, 3, 1, 1], ALL, D),
    form(b"vpshrdw", L::NdsImm, [0x72, 3, 1, 1], ALL, (16, 3)),
    form(b"vpshrdd", L::NdsImm, [0x73, 3, 1, 0], ALL, S),
    form(b"vpshrdq", L::NdsImm, [0x73, 3, 1, 1], ALL, D),
    form(b"vdbpsadbw", L::NdsImm, [0x42, 3, 1, 0], ALL, (16, 3)),
    form(b"vpmadd52luq", L::Nds, [0xb4, 2, 1, 1], ALL, D),
    form(b"vpmadd52huq", L::Nds, [0xb5, 2, 1, 1], ALL, D),
    form(b"vpdpbusds", L::Nds, [0x51, 2, 1, 0], ALL, S),
    form(b"vpdpwssd", L::Nds, [0x52, 2, 1, 0], ALL, S),
    form(b"vpdpwssds", L::Nds, [0x53, 2, 1, 0], ALL, S),
    form(b"vplzcntd", L::Unary, [0x44, 2, 1, 0], ALL, S),
    form(b"vplzcntq", L::Unary, [0x44, 2, 1, 1], ALL, D),
    form(b"vpopcntb", L::Unary, [0x54, 2, 1, 0], ALL, (8, 3)),
    form(b"vpopcntw", L::Unary, [0x54, 2, 1, 1], ALL, (16, 3)),
    form(b"vpopcntd", L::Unary, [0x55, 2, 1, 0], ALL, S),
    form(b"vpopcntq", L::Unary, [0x55, 2, 1, 1], ALL, D),
    form(b"vpconflictd", L::Unary, [0xc4, 2, 1, 0], ALL, S),
    form(b"vpconflictq", L::Unary, [0xc4, 2, 1, 1], ALL, D),
    truncate(b"vpmovuswb", 0x10, 2),
    truncate(b"vpmovusdb", 0x11, 4),
    truncate(b"vpmovusqb", 0x12, 8),
    truncate(b"vpmovusdw", 0x13, 2),
    truncate(b"vpmovusqw", 0x14, 4),
    truncate(b"vpmovusqd", 0x15, 2),
    truncate(b"vpmovswb", 0x20, 2),
    truncate(b"vpmovsdb", 0x21, 4),
    truncate(b"vpmovsqb", 0x22, 8),
    truncate(b"vpmovsdw", 0x23, 2),
    truncate(b"vpmovsqw", 0x24, 4),
    truncate(b"vpmovsqd", 0x25, 2),
    truncate(b"vpmovwb", 0x30, 2),
    truncate(b"vpmovdb", 0x31, 4),
    truncate(b"vpmovqb", 0x32, 8),
    truncate(b"vpmovdw", 0x33, 2),
    truncate(b"vpmovqw", 0x34, 4),
    truncate(b"vpmovqd", 0x35, 2),
    // Floating point.
    form(b"vscalefps", L::Nds, [0x2c, 2, 1, 0], ALL, S),
    form(b"vscalefpd", L::Nds, [0x2c, 2, 1, 1], ALL, D),
    form(b"vscalefss", L::Nds, [0x2d, 2, 1, 0], (1, 32), (32, 3)),
    form(b"vscalefsd", L::Nds, [0x2d, 2, 1, 1], (1, 64), (64, 3)),
    form(b"vgetexpps", L::Unary, [0x42, 2, 1, 0], ALL, S),
    form(b"vgetexppd", L::Unary, [0x42, 2, 1, 1], ALL, D),
    form(b"vgetexpss", L::Nds, [0x43, 2, 1, 0], (1, 32), (32, 3)),
    form(b"vgetexpsd", L::Nds, [0x43, 2, 1, 1], (1, 64), (64, 3)),
    form(b"vrcp14ps", L::Unary, [0x4c, 2, 1, 0], ALL, S),
    form(b"vrcp14pd", L::Unary, [0x4c, 2, 1, 1], ALL, D),
    form(b"vrcp14ss", L::Nds, [0x4d, 2, 1, 0], (1, 32), (32, 3)),
    form(b"vrcp14sd", L::Nds, [0x4d, 2, 1, 1], (1, 64), (64, 3)),
    form(b"vrsqrt14ps", L::Unary, [0x4e, 2, 1, 0], ALL, S),
    form(b"vrsqrt14pd", L::Unary, [0x4e, 2, 1, 1], ALL, D),
    form(b"vrsqrt14ss", L::Nds, [0x4f, 2, 1, 0], (1, 32), (32, 3)),
    form(b"vrsqrt14sd", L::Nds, [0x4f, 2, 1, 1], (1, 64), (64, 3)),
    form(b"vrndscaleps", L::UnaryImm, [0x08, 3, 1, 0], ALL, S),
    form(b"vrndscalepd", L::UnaryImm, [0x09, 3, 1, 1], ALL, D),
    form(b"vrndscaless", L::NdsImm, [0x0a, 3, 1, 0], (1, 32), (32, 3)),
    form(b"vrndscalesd", L::NdsImm, [0x0b, 3, 1, 1], (1, 64), (64, 3)),
    form(b"vgetmantps", L::UnaryImm, [0x26, 3, 1, 0], ALL, S),
    form(b"vgetmantpd", L::UnaryImm, [0x26, 3, 1, 1], ALL, D),
    form(b"vgetmantss", L::NdsImm, [0x27, 3, 1, 0], (1, 32), (32, 3)),
    form(b"vgetmantsd", L::NdsImm, [0x27, 3, 1, 1], (1, 64), (64, 3)),
    form(b"vrangeps", L::NdsImm, [0x50, 3, 1, 0], ALL, S),
    form(b"vrangepd", L::NdsImm, [0x50, 3, 1, 1], ALL, D),
    form(b"vrangess", L::NdsImm, [0x51, 3, 1, 0], (1, 32), (32, 3)),
    form(b"vrangesd", L::NdsImm, [0x51, 3, 1, 1], (1, 64), (64, 3)),
    form(b"vfixupimmps", L::NdsImm, [0x54, 3, 1, 0], ALL, S),
    form(b"vfixupimmpd", L::NdsImm, [0x54, 3, 1, 1], ALL, D),
    form(b"vfixupimmss", L::NdsImm, [0x55, 3, 1, 0], (1, 32), (32, 3)),
    form(b"vfixupimmsd", L::NdsImm, [0x55, 3, 1, 1], (1, 64), (64, 3)),
    form(b"vreduceps", L::UnaryImm, [0x56, 3, 1, 0], ALL, S),
    form(b"vreducepd", L::UnaryImm, [0x56, 3, 1, 1], ALL, D),
    form(b"vreducess", L::NdsImm, [0x57, 3, 1, 0], (1, 32), (32, 3)),
    form(b"vreducesd", L::NdsImm, [0x57, 3, 1, 1], (1, 64), (64, 3)),
    // Conversions.
    form(b"vcvtudq2ps", L::Unary, [0x7a, 1, 3, 0], ALL, S),
    form(b"vcvtps2udq", L::Unary, [0x79, 1, 0, 0], ALL, S),
    form(b"vcvttps2udq", L::Unary, [0x78, 1, 0, 0], ALL, S),
    form(b"vcvtqq2pd", L::Unary, [0xe6, 1, 2, 1], ALL, D),
    form(b"vcvtuqq2pd", L::Unary, [0x7a, 1, 2, 1], ALL, D),
    form(b"vcvtpd2qq", L::Unary, [0x7b, 1, 1, 1], ALL, D),
    form(b"vcvttpd2qq", L::Unary, [0x7a, 1, 1, 1], ALL, D),
    form(b"vcvtpd2uqq", L::Unary, [0x79, 1, 1, 1], ALL, D),
    form(b"vcvttpd2uqq", L::Unary, [0x78, 1, 1, 1], ALL, D),
    form(b"vcvtudq2pd", L::Widen, [0x7a, 1, 2, 0], (7, 64), S),
    form(b"vcvtps2qq", L::Widen, [0x7b, 1, 1, 0], (7, 64), S),
    form(b"vcvttps2qq", L::Widen, [0x7a, 1, 1, 0], (7, 64), S),
    form(b"vcvtps2uqq", L::Widen, [0x79, 1, 1, 0], (7, 64), S),
    form(b"vcvttps2uqq", L::Widen, [0x78, 1, 1, 0], (7, 64), S),
    form(b"vcvtqq2ps", L::Narrow, [0x5b, 1, 0, 1], ALL, D),
    form(b"vcvtuqq2ps", L::Narrow, [0x7a, 1, 3, 1], ALL, D),
    form(b"vcvtpd2udq", L::Narrow, [0x79, 1, 0, 1], ALL, D),
    form(b"vcvttpd2udq", L::Narrow, [0x78, 1, 0, 1], ALL, D),
    // Broadcasts.
    form(
        b"vbroadcastf32x2",
        L::Broadcast,
        [0x19, 2, 1, 0],
        (6, 64),
        (32, 3),
    ),
    form(
        b"vbroadcasti32x2",
        L::Broadcast,
        [0x59, 2, 1, 0],
        (7, 64),
        (32, 3),
    ),
    form(
        b"vbroadcastf32x4",
        L::Broadcast,
        [0x1a, 2, 1, 0],
        (6, 128),
        (32, 3),
    ),
    form(
        b"vbroadcastf64x2",
        L::Broadcast,
        [0x1a, 2, 1, 1],
        (6, 128),
        (64, 3),
    ),
    form(
        b"vbroadcasti32x4",
        L::Broadcast,
        [0x5a, 2, 1, 0],
        (6, 128),
        (32, 3),
    ),
    form(
        b"vbroadcasti64x2",
        L::Broadcast,
        [0x5a, 2, 1, 1],
        (6, 128),
        (64, 3),
    ),
    form(
        b"vbroadcastf32x8",
        L::Broadcast,
        [0x1b, 2, 1, 0],
        (4, 256),
        (32, 3),
    ),
    form(
        b"vbroadcastf64x4",
        L::Broadcast,
        [0x1b, 2, 1, 1],
        (4, 256),
        (64, 3),
    ),
    form(
        b"vbroadcasti32x8",
        L::Broadcast,
        [0x5b, 2, 1, 0],
        (4, 256),
        (32, 3),
    ),
    form(
        b"vbroadcasti64x4",
        L::Broadcast,
        [0x5b, 2, 1, 1],
        (4, 256),
        (64, 3),
    ),
    form(
        b"vpbroadcastb",
        L::BroadcastGpr,
        [0x7a, 2, 1, 0],
        ALL,
        (8, 3),
    ),
    form(
        b"vpbroadcastd",
        L::BroadcastGpr,
        [0x7c, 2, 1, 0],
        ALL,
        (32, 3),
    ),
    form(
        b"vpbroadcastq",
        L::BroadcastGpr,
        [0x7c, 2, 1, 1],
        ALL,
        (64, 3),
    ),
    // Masks.
    form(b"vcmppd", L::CompareMask, [0xc2, 1, 1, 1], ALL, (64, 5)),
    form(b"vcmpss", L::CompareMask, [0xc2, 1, 2, 0], (1, 32), (32, 1)),
    form(b"vcmpsd", L::CompareMask, [0xc2, 1, 3, 1], (1, 64), (64, 1)),
    form(b"vpcmpb", L::CompareMask, [0x3f, 3, 1, 0], ALL, (8, 1)),
    form(b"vpcmpw", L::CompareMask, [0x3f, 3, 1, 1], ALL, (16, 1)),
    form(b"vpcmpd", L::CompareMask, [0x1f, 3, 1, 0], ALL, (32, 5)),
    form(b"vpcmpq", L::CompareMask, [0x1f, 3, 1, 1], ALL, (64, 5)),
    form(b"vpcmpub", L::CompareMask, [0x3e, 3, 1, 0], ALL, (8, 1)),
    form(b"vpcmpuw", L::CompareMask, [0x3e, 3, 1, 1], ALL, (16, 1)),
    form(b"vpcmpud", L::CompareMask, [0x1e, 3, 1, 0], ALL, (32, 5)),
    form(b"vpcmpuq", L::CompareMask, [0x1e, 3, 1, 1], ALL, (64, 5)),
    form(b"vpcmpeqb", L::TestMask, [0x74, 1, 1, 0], ALL, (8, 1)),
    form(b"vpcmpeqw", L::TestMask, [0x75, 1, 1, 0], ALL, (16, 1)),
    form(b"vpcmpeqd", L::TestMask, [0x76, 1, 1, 0], ALL, (32, 5)),
    form(b"vpcmpeqq", L::TestMask, [0x29, 2, 1, 1], ALL, (64, 5)),
    form(b"vpcmpgtb", L::TestMask, [0x64, 1, 1, 0], ALL, (8, 1)),
    form(b"vpcmpgtw", L::TestMask, [0x65, 1, 1, 0], ALL, (16, 1)),
    form(b"vpcmpgtd", L::TestMask, [0x66, 1, 1, 0], ALL, (32, 5)),
    form(b"vpcmpgtq", L::TestMask, [0x37, 2, 1, 1], ALL, (64, 5)),
    form(b"vptestmb", L::TestMask, [0x26, 2, 1, 0], ALL, (8, 1)),
    form(b"vptestmw", L::TestMask, [0x26, 2, 1, 1], ALL, (16, 1)),
    form(b"vptestmd", L::TestMask, [0x27, 2, 1, 0], ALL, (32, 5)),
    form(b"vptestmq", L::TestMask, [0x27, 2, 1, 1], ALL, (64, 5)),
    form(b"vptestnmb", L::TestMask, [0x26, 2, 2, 0], ALL, (8, 1)),
    form(b"vptestnmw", L::TestMask, [0x26, 2, 2, 1], ALL, (16, 1)),
    form(b"vptestnmd", L::TestMask, [0x27, 2, 2, 0], ALL, (32, 5)),
    form(b"vptestnmq", L::TestMask, [0x27, 2, 2, 1], ALL, (64, 5)),
    form(b"vfpclassps", L::ClassMask, [0x66, 3, 1, 0], ALL, (32, 1)),
    form(b"vfpclasspd", L::ClassMask, [0x66, 3, 1, 1], ALL, (64, 1)),
    form(
        b"vfpclassss",
        L::ClassMask,
        [0x67, 3, 1, 0],
        (1, 32),
        (32, 1),
    ),
    form(
        b"vfpclasssd",
        L::ClassMask,
        [0x67, 3, 1, 1],
        (1, 64),
        (64, 1),
    ),
    form(b"vpmovm2b", L::FromMask, [0x28, 2, 2, 0], ALL, (8, 0)),
    form(b"vpmovm2w", L::FromMask, [0x28, 2, 2, 1], ALL, (16, 0)),
    form(b"vpmovm2d", L::FromMask, [0x38, 2, 2, 0], ALL, (32, 0)),
    form(b"vpmovm2q", L::FromMask, [0x38, 2, 2, 1], ALL, (64, 0)),
    form(
        b"vpbroadcastmb2q",
        L::FromMask,
        [0x2a, 2, 2, 1],
        ALL,
        (64, 0),
    ),
    form(
        b"vpbroadcastmw2d",
        L::FromMask,
        [0x3a, 2, 2, 0],
        ALL,
        (32, 0),
    ),
    form(b"vpmovb2m", L::ToMask, [0x29, 2, 2, 0], ALL, (8, 0)),
    form(b"vpmovw2m", L::ToMask, [0x29, 2, 2, 1], ALL, (16, 0)),
    form(b"vpmovd2m", L::ToMask, [0x39, 2, 2, 0], ALL, (32, 0)),
    form(b"vpmovq2m", L::ToMask, [0x39, 2, 2, 1], ALL, (64, 0)),
];

pub fn wide_evex_forms() -> &'static [EvexForm] {
    WIDE_FORMS
}

/// An instruction on mask registers alone.
#[derive(Clone, Copy)]
pub struct MaskForm {
    /// Without the letter of its size.
    pub stem: &'static [u8],
    pub opcode: u8,
    pub operands: MaskOperands,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MaskOperands {
    /// A result and two operands.
    Three,
    /// A result and an operand, or two operands that the flags compare.
    Two,
    /// A result, an operand and an immediate.
    Shift,
}

pub fn mask_forms() -> &'static [MaskForm] {
    const fn form(stem: &'static [u8], opcode: u8, operands: MaskOperands) -> MaskForm {
        MaskForm {
            stem,
            opcode,
            operands,
        }
    }
    use MaskOperands::{Shift, Three, Two};
    static FORMS: &[MaskForm] = &[
        form(b"kand", 0x41, Three),
        form(b"kandn", 0x42, Three),
        form(b"knot", 0x44, Two),
        form(b"kor", 0x45, Three),
        form(b"kxnor", 0x46, Three),
        form(b"kxor", 0x47, Three),
        form(b"kadd", 0x4a, Three),
        form(b"kortest", 0x98, Two),
        form(b"ktest", 0x99, Two),
        form(b"kshiftr", 0x30, Shift),
        form(b"kshiftl", 0x32, Shift),
    ];
    FORMS
}
