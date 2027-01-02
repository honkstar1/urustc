//! The features of a whole crate: its processor's (`-C target-cpu`), changed
//! by `-C target-feature`.
//!
//! The tables are what rustc 1.101 prints as `cfg(target_feature)` for each
//! processor that LLVM knows, without the features that others imply, also
//! by the names that LLVM takes and does not list (`apple-m1`).

use super::features::{Features, Stability, Table};
use crate::configuration::{Platform, Processor};

/// Processors with the same features: their names, and the features.
type Processors = (&'static str, &'static str);

/// Why a crate cannot have the features that its command line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Rust has no feature of the name, or doesn't let it be set.
    Unknown(String),
    /// The code of every crate needs the feature.
    Needed(&'static str),
    /// No crate's code can use the feature.
    Unsupported(&'static str),
    /// Two features that stand for one of the processor's.
    Tied(&'static str, &'static str),
}

/// What is odd about `-C target-feature`, but no error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// A word without its sign, which is ignored.
    Prefix(String),
    /// A feature that isn't stable.
    Unstable(&'static str),
}

/// The features of `platform`'s processor `name`.
pub fn processor(platform: Platform, name: &str) -> Option<Features> {
    let processors = match platform.processor() {
        Processor::X86_64 => X86,
        Processor::AArch64 => AARCH64,
        Processor::Wasm32 => WASM,
    };
    let (_, features) = processors
        .iter()
        .find(|(names, _)| names.split(' ').any(|known| known == name))?;
    // Which way atomic operations are made is the system's, not the processor's.
    let features = features.split_whitespace();
    let features = features.filter(|name| platform.is_linux() || *name != "outline-atomics");
    let table = Table::of(platform);
    // The oldest processor for Windows has more than the oldest of its kind.
    let least = match platform.is_windows() {
        true => table.usual(),
        false => Features::default(),
    };
    Some(table.set(features).union(least))
}

/// The features that the code of every crate for `platform` relies on: those
/// of its calling convention, and all that its instructions are of.
fn needed(platform: Platform) -> Features {
    match platform.processor() {
        Processor::X86_64 => Table::of(platform).set(["sse2", "x87"]),
        Processor::AArch64 => Table::of(platform).set(["neon"]),
        Processor::Wasm32 => Table::of(platform).usual(),
    }
}

/// `set` as `changes`, the words of `-C target-feature`, make it. A feature
/// comes with all that it implies, and leaves with all that imply it.
pub fn changed(
    platform: Platform,
    mut set: Features,
    changes: &[&str],
) -> Result<(Features, Vec<Doubt>), Refusal> {
    let table = Table::of(platform);
    let mut doubts = Vec::new();
    // Which of the tied features are named, and how.
    let mut tied = [None; 2];
    for &word in changes {
        let (name, on) = match (word.strip_prefix('+'), word.strip_prefix('-')) {
            (Some(name), _) => (name, true),
            (_, Some(name)) => (name, false),
            _ if word.is_empty() => continue,
            _ => {
                doubts.push(Doubt::Prefix(word.to_owned()));
                continue;
            }
        };
        let unknown = || Refusal::Unknown(name.to_owned());
        let at = table.index(name).ok_or_else(unknown)?;
        match table.stability(at) {
            Stability::Stable => {}
            Stability::Unstable(_) => doubts.push(Doubt::Unstable(table.name(at))),
            Stability::Forbidden => return Err(unknown()),
        }
        let moved = match on {
            true => table.enabled(at),
            false => table.dependents(at),
        };
        set = match on {
            true => set.union(moved),
            false => set.without(moved),
        };
        for (known, name) in tied.iter_mut().zip(TIED) {
            if table.has(moved, name) {
                *known = Some(on);
            }
        }
    }
    if let Some(at) = needed(platform).without(set).places().next() {
        return Err(Refusal::Needed(table.name(at)));
    }
    if table.has(set, ATOMICS) {
        return Err(Refusal::Unsupported(ATOMICS));
    }
    match tied[0] == tied[1] {
        true => Ok((set, doubts)),
        false => Err(Refusal::Tied(TIED[0], TIED[1])),
    }
}

/// Pointer authentication's two keys, one feature of a processor.
const TIED: [&str; 2] = ["paca", "pacg"];

/// WebAssembly's threads: its code here has one.
const ATOMICS: &str = "atomics";

/// The x86-64 processors: LLVM names 32-bit ones as well, which have no 64-bit code.
const X86: &[Processors] = &[
    (
        "alderlake gracemont meteorlake raptorlake",
        "adx avxvnni bmi1 bmi2 clflushopt cmpxchg16b f16c fma fxsr gfni lahfsahf lzcnt movbe \
         movdir64b movdiri popcnt prfchw rdrand rdseed sha vaes vpclmulqdq widekl x87 xsavec \
         xsaveopt xsaves",
    ),
    (
        "amdfam10 barcelona",
        "cmpxchg16b fxsr lahfsahf lzcnt popcnt prfchw sse4a x87",
    ),
    (
        "arrowlake grandridge sierraforest",
        "adx avxifma avxneconvert avxvnni avxvnniint8 bmi1 bmi2 clflushopt cmpxchg16b f16c \
         fma fxsr gfni lahfsahf lzcnt movbe movdir64b movdiri popcnt prfchw rdrand rdseed sha \
         vaes vpclmulqdq widekl x87 xsavec xsaveopt xsaves",
    ),
    (
        "arrowlake-s arrowlake_s lunarlake",
        "adx avxifma avxneconvert avxvnni avxvnniint16 avxvnniint8 bmi1 bmi2 clflushopt \
         cmpxchg16b f16c fma fxsr gfni lahfsahf lzcnt movbe movdir64b movdiri popcnt prfchw \
         rdrand rdseed sha sha512 sm3 sm4 vaes vpclmulqdq widekl x87 xsavec xsaveopt xsaves",
    ),
    ("athlon-fx athlon64 k8 opteron", "fxsr prfchw sse2 x87"),
    (
        "athlon64-sse3 k8-sse3 opteron-sse3",
        "cmpxchg16b fxsr prfchw sse3 x87",
    ),
    ("atom bonnell", "cmpxchg16b fxsr lahfsahf movbe ssse3 x87"),
    (
        "atom_sse4_2 silvermont slm",
        "cmpxchg16b fxsr lahfsahf movbe pclmulqdq popcnt prfchw rdrand sse4.2 x87",
    ),
    (
        "atom_sse4_2_movbe goldmont goldmont-plus goldmont_plus",
        "aes clflushopt cmpxchg16b fxsr lahfsahf movbe pclmulqdq popcnt prfchw rdrand rdseed \
         sha sse4.2 x87 xsavec xsaveopt xsaves",
    ),
    (
        "bdver1",
        "aes cmpxchg16b fxsr lahfsahf lzcnt pclmulqdq popcnt prfchw x87 xop xsave",
    ),
    (
        "bdver2",
        "aes bmi1 cmpxchg16b f16c fma fxsr lahfsahf lzcnt pclmulqdq popcnt prfchw tbm x87 xop \
         xsave",
    ),
    (
        "bdver3",
        "aes bmi1 cmpxchg16b f16c fma fxsr lahfsahf lzcnt pclmulqdq popcnt prfchw tbm x87 xop \
         xsaveopt",
    ),
    (
        "bdver4",
        "aes avx2 bmi1 bmi2 cmpxchg16b f16c fma fxsr lahfsahf lzcnt movbe pclmulqdq popcnt \
         prfchw rdrand tbm x87 xop xsaveopt",
    ),
    (
        "broadwell core_5th_gen_avx core_5th_gen_avx_tsx",
        "adx avx2 bmi1 bmi2 cmpxchg16b ermsb f16c fma fxsr lahfsahf lzcnt movbe pclmulqdq \
         popcnt prfchw rdrand rdseed x87 xsaveopt",
    ),
    (
        "btver1",
        "cmpxchg16b fxsr lahfsahf lzcnt popcnt prfchw sse4a ssse3 x87",
    ),
    (
        "btver2",
        "aes bmi1 cmpxchg16b f16c fxsr lahfsahf lzcnt movbe pclmulqdq popcnt prfchw sse4a x87 \
         xsaveopt",
    ),
    (
        "c86-4g-m4 c86-4g-m6 znver1 znver2",
        "adx aes avx2 bmi1 bmi2 clflushopt cmpxchg16b f16c fma fxsr lahfsahf lzcnt movbe \
         pclmulqdq popcnt prfchw rdrand rdseed sha sse4a x87 xsavec xsaveopt xsaves",
    ),
    (
        "c86-4g-m7 c86-4g-m8 znver4",
        "adx avx512bf16 avx512bitalg avx512cd avx512dq avx512ifma avx512vbmi avx512vbmi2 \
         avx512vl avx512vnni avx512vpopcntdq bmi1 bmi2 clflushopt cmpxchg16b fxsr gfni \
         lahfsahf lzcnt movbe popcnt prfchw rdrand rdseed sha sse4a vaes vpclmulqdq x87 \
         xsavec xsaveopt xsaves",
    ),
    (
        "cannonlake",
        "adx aes avx512cd avx512dq avx512ifma avx512vbmi avx512vl bmi1 bmi2 clflushopt \
         cmpxchg16b ermsb fxsr lahfsahf lzcnt movbe pclmulqdq popcnt prfchw rdrand rdseed sha \
         x87 xsavec xsaveopt xsaves",
    ),
    (
        "cascadelake",
        "adx aes avx512bw avx512cd avx512dq avx512vl avx512vnni bmi1 bmi2 clflushopt \
         cmpxchg16b ermsb fxsr lahfsahf lzcnt movbe pclmulqdq popcnt prfchw rdrand rdseed x87 \
         xsavec xsaveopt xsaves",
    ),
    (
        "clearwaterforest pantherlake wildcatlake",
        "adx avxifma avxneconvert avxvnni avxvnniint16 avxvnniint8 bmi1 bmi2 clflushopt \
         cmpxchg16b f16c fma fxsr gfni lahfsahf lzcnt movbe movdir64b movdiri popcnt prfchw \
         rdrand rdseed sha sha512 sm3 sm4 vaes vpclmulqdq x87 xsavec xsaveopt xsaves",
    ),
    (
        "cooperlake",
        "adx aes avx512bf16 avx512cd avx512dq avx512vl avx512vnni bmi1 bmi2 clflushopt \
         cmpxchg16b ermsb fxsr lahfsahf lzcnt movbe pclmulqdq popcnt prfchw rdrand rdseed x87 \
         xsavec xsaveopt xsaves",
    ),
    (
        "core-avx-i core_3rd_gen_avx ivybridge",
        "cmpxchg16b f16c fxsr lahfsahf pclmulqdq popcnt rdrand x87 xsaveopt",
    ),
    (
        "core-avx2 core_4th_gen_avx core_4th_gen_avx_tsx haswell",
        "avx2 bmi1 bmi2 cmpxchg16b ermsb f16c fma fxsr lahfsahf lzcnt movbe pclmulqdq popcnt \
         rdrand x87 xsaveopt",
    ),
    (
        "core2 core_2_duo_ssse3",
        "cmpxchg16b fxsr lahfsahf ssse3 x87",
    ),
    (
        "core_2_duo_sse4_1 penryn",
        "cmpxchg16b fxsr lahfsahf sse4.1 x87",
    ),
    (
        "core_2nd_gen_avx corei7-avx sandybridge",
        "avx cmpxchg16b fxsr lahfsahf pclmulqdq popcnt x87 xsaveopt",
    ),
    (
        "core_aes_pclmulqdq westmere",
        "cmpxchg16b fxsr lahfsahf pclmulqdq popcnt sse4.2 x87",
    ),
    (
        "core_i7_sse4_2 corei7 nehalem x86-64-v2",
        "cmpxchg16b fxsr lahfsahf popcnt sse4.2 x87",
    ),
    (
        "diamondrapids",
        "adx amx-avx512 amx-bf16 amx-complex amx-fp16 amx-fp8 amx-int8 amx-movrs avx10.2 \
         avxifma avxneconvert bmi1 bmi2 clflushopt cmpxchg16b ermsb fxsr gfni lahfsahf lzcnt \
         movbe movdir64b movdiri movrs popcnt prfchw rdrand rdseed sha sha512 sm3 sm4 vaes \
         vpclmulqdq x87 xsavec xsaveopt xsaves",
    ),
    (
        "emeraldrapids sapphirerapids",
        "adx amx-bf16 amx-int8 avx512bf16 avx512bitalg avx512cd avx512dq avx512fp16 \
         avx512ifma avx512vbmi avx512vbmi2 avx512vl avx512vnni avx512vpopcntdq avxvnni bmi1 \
         bmi2 clflushopt cmpxchg16b ermsb fxsr gfni lahfsahf lzcnt movbe movdir64b movdiri \
         popcnt prfchw rdrand rdseed sha vaes vpclmulqdq x87 xsavec xsaveopt xsaves",
    ),
    ("generic", "sse2 x87"),
    (
        "graniterapids",
        "adx amx-bf16 amx-fp16 amx-int8 avx512bf16 avx512bitalg avx512cd avx512dq avx512fp16 \
         avx512ifma avx512vbmi avx512vbmi2 avx512vl avx512vnni avx512vpopcntdq avxvnni bmi1 \
         bmi2 clflushopt cmpxchg16b ermsb fxsr gfni lahfsahf lzcnt movbe movdir64b movdiri \
         popcnt prfchw rdrand rdseed sha vaes vpclmulqdq x87 xsavec xsaveopt xsaves",
    ),
    (
        "graniterapids-d graniterapids_d",
        "adx amx-bf16 amx-complex amx-fp16 amx-int8 avx512bf16 avx512bitalg avx512cd avx512dq \
         avx512fp16 avx512ifma avx512vbmi avx512vbmi2 avx512vl avx512vnni avx512vpopcntdq \
         avxvnni bmi1 bmi2 clflushopt cmpxchg16b ermsb fxsr gfni lahfsahf lzcnt movbe \
         movdir64b movdiri popcnt prfchw rdrand rdseed sha vaes vpclmulqdq x87 xsavec \
         xsaveopt xsaves",
    ),
    (
        "icelake-client icelake-server icelake_client icelake_server rocketlake",
        "adx avx512bitalg avx512cd avx512dq avx512ifma avx512vbmi avx512vbmi2 avx512vl \
         avx512vnni avx512vpopcntdq bmi1 bmi2 clflushopt cmpxchg16b ermsb fxsr gfni lahfsahf \
         lzcnt movbe popcnt prfchw rdrand rdseed sha vaes vpclmulqdq x87 xsavec xsaveopt \
         xsaves",
    ),
    (
        "knl mic_avx512",
        "adx aes avx512cd bmi1 bmi2 cmpxchg16b fxsr lahfsahf lzcnt movbe pclmulqdq popcnt \
         prfchw rdrand rdseed x87 xsaveopt",
    ),
    (
        "knm",
        "adx aes avx512cd avx512vpopcntdq bmi1 bmi2 cmpxchg16b fxsr lahfsahf lzcnt movbe \
         pclmulqdq popcnt prfchw rdrand rdseed x87 xsaveopt",
    ),
    ("nocona", "cmpxchg16b fxsr sse3 x87"),
    (
        "novalake",
        "adx avx10.2 avxifma avxneconvert bmi1 bmi2 clflushopt cmpxchg16b fxsr gfni lahfsahf \
         lzcnt movbe movdir64b movdiri movrs popcnt prfchw rdrand rdseed sha sha512 sm3 sm4 \
         vaes vpclmulqdq x87 xsavec xsaveopt xsaves",
    ),
    (
        "skx skylake-avx512 skylake_avx512",
        "adx aes avx512bw avx512cd avx512dq avx512vl bmi1 bmi2 clflushopt cmpxchg16b ermsb \
         fxsr lahfsahf lzcnt movbe pclmulqdq popcnt prfchw rdrand rdseed x87 xsavec xsaveopt \
         xsaves",
    ),
    (
        "skylake",
        "adx aes avx2 bmi1 bmi2 clflushopt cmpxchg16b ermsb f16c fma fxsr lahfsahf lzcnt \
         movbe pclmulqdq popcnt prfchw rdrand rdseed x87 xsavec xsaveopt xsaves",
    ),
    (
        "tigerlake",
        "adx avx512bitalg avx512cd avx512dq avx512ifma avx512vbmi avx512vbmi2 avx512vl \
         avx512vnni avx512vp2intersect avx512vpopcntdq bmi1 bmi2 clflushopt cmpxchg16b ermsb \
         fxsr gfni lahfsahf lzcnt movbe movdir64b movdiri popcnt prfchw rdrand rdseed sha \
         vaes vpclmulqdq x87 xsavec xsaveopt xsaves",
    ),
    (
        "tremont",
        "aes clflushopt cmpxchg16b fxsr gfni lahfsahf movbe pclmulqdq popcnt prfchw rdrand \
         rdseed sha sse4.2 x87 xsavec xsaveopt xsaves",
    ),
    ("x86-64", "fxsr sse2 x87"),
    (
        "x86-64-v3",
        "avx2 bmi1 bmi2 cmpxchg16b f16c fma fxsr lahfsahf lzcnt movbe popcnt x87 xsave",
    ),
    (
        "x86-64-v4",
        "avx512bw avx512cd avx512dq avx512vl bmi1 bmi2 cmpxchg16b fxsr lahfsahf lzcnt movbe \
         popcnt x87 xsave",
    ),
    (
        "znver3",
        "adx bmi1 bmi2 clflushopt cmpxchg16b f16c fma fxsr lahfsahf lzcnt movbe popcnt prfchw \
         rdrand rdseed sha sse4a vaes vpclmulqdq x87 xsavec xsaveopt xsaves",
    ),
    (
        "znver5",
        "adx avx512bf16 avx512bitalg avx512cd avx512dq avx512ifma avx512vbmi avx512vbmi2 \
         avx512vl avx512vnni avx512vp2intersect avx512vpopcntdq avxvnni bmi1 bmi2 clflushopt \
         cmpxchg16b fxsr gfni lahfsahf lzcnt movbe movdir64b movdiri popcnt prfchw rdrand \
         rdseed sha sse4a vaes vpclmulqdq x87 xsavec xsaveopt xsaves",
    ),
    (
        "znver6",
        "adx avx512bf16 avx512bitalg avx512cd avx512dq avx512fp16 avx512ifma avx512vbmi \
         avx512vbmi2 avx512vl avx512vnni avx512vp2intersect avx512vpopcntdq avxifma \
         avxneconvert avxvnni avxvnniint8 bmi1 bmi2 clflushopt cmpxchg16b fxsr gfni lahfsahf \
         lzcnt movbe movdir64b movdiri popcnt prfchw rdrand rdseed sha sse4a vaes vpclmulqdq \
         x87 xsavec xsaveopt xsaves",
    ),
];

/// The AArch64 processors.
const AARCH64: &[Processors] = &[
    ("a64fx", "aes fcma outline-atomics pmuv3 sha2 sve v8.2a"),
    (
        "ampere1",
        "aes ecv fcma flagm2 fp16 frintts lse2 outline-atomics pmuv3 rand rcpc2 sha3 v8.6a",
    ),
    (
        "ampere1a",
        "aes ecv fcma flagm2 fp16 frintts lse2 mte outline-atomics pmuv3 rand rcpc2 sha3 sm4 \
         v8.6a",
    ),
    (
        "ampere1b",
        "aes cssc ecv fcma flagm2 fp16 frintts lse2 mte outline-atomics pmuv3 rand rcpc2 sha3 \
         sm4 v8.7a",
    ),
    (
        "ampere1c",
        "aes cssc ecv fcma fhm flagm2 fp8fma frintts lse2 mte outline-atomics pmuv3 rand \
         rcpc2 sha3 sm4 sve-b16b16 sve2 v9.2a",
    ),
    (
        "apple-a10",
        "aes crc lor outline-atomics pan pmuv3 rdm sha2 vh",
    ),
    ("apple-a11", "aes fp16 outline-atomics pmuv3 sha2 v8.2a"),
    (
        "apple-a12 apple-s4 apple-s5",
        "aes fcma fp16 outline-atomics pmuv3 sha2 v8.3a",
    ),
    (
        "apple-a13 apple-s6",
        "aes fcma fhm lse2 outline-atomics pmuv3 rcpc2 sha3 v8.4a",
    ),
    (
        "apple-a14 apple-m1",
        "aes dpb2 fcma fhm flagm2 frintts lse2 outline-atomics pmuv3 rcpc2 sb sha3 ssbs v8.4a",
    ),
    (
        "apple-a15 apple-a16 apple-a17 apple-m2 apple-m3 apple-s9",
        "aes ecv fcma fhm flagm2 frintts lse2 outline-atomics pmuv3 rcpc2 sha3 v8.6a",
    ),
    ("apple-a7 cyclone", "aes outline-atomics pmuv3 sha2"),
    (
        "apple-m4",
        "aes ecv fcma fhm flagm2 frintts lse2 outline-atomics pmuv3 rcpc2 sha3 sme-f64f64 \
         sme-i16i64 sme2 v8.7a",
    ),
    (
        "apple-latest apple-m5",
        "aes cssc ecv fcma fhm flagm2 frintts hbc lse2 mte outline-atomics pmuv3 rcpc2 sha3 \
         sme-b16b16 sme-f16f16 sme-f64f64 sme-i16i64 sme2p1 v8.7a",
    ),
    (
        "c1-nano",
        "ecv fcma fhm flagm2 frintts lse2 mte outline-atomics pmuv3 rcpc3 sme2 sve2 v9.3a",
    ),
    (
        "c1-premium c1-pro c1-ultra",
        "ecv fcma fhm flagm2 frintts lse2 mte outline-atomics pmuv3 rcpc3 sme2 spe sve2 v9.3a",
    ),
    ("carmel", "aes fp16 outline-atomics sha2 v8.2a"),
    (
        "cortex-a320 cortex-a520 cortex-a520ae",
        "ecv fcma fhm flagm2 frintts lse2 mte outline-atomics pmuv3 rcpc2 sve2 v9.2a",
    ),
    (
        "cortex-a34 cortex-a35 cortex-a53 cortex-a57 cortex-a72 cortex-a73 exynos-m3 kryo \
         thunderx thunderxt81 thunderxt83 thunderxt88",
        "aes crc outline-atomics pmuv3 sha2",
    ),
    (
        "cortex-a510 cortex-a710 cortex-x2 neoverse-n2",
        "bf16 fcma fhm flagm2 frintts i8mm lse2 mte outline-atomics pmuv3 rcpc2 sve2 v9a",
    ),
    (
        "cortex-a55 cortex-a75",
        "aes dotprod fp16 outline-atomics pmuv3 rcpc sha2 v8.2a",
    ),
    (
        "cortex-a65 cortex-a65ae cortex-a76 cortex-a76ae cortex-a77 neoverse-e1",
        "aes dotprod fp16 outline-atomics pmuv3 rcpc sha2 ssbs v8.2a",
    ),
    (
        "cortex-a715 cortex-x3",
        "bf16 fcma fhm flagm2 frintts i8mm lse2 mte outline-atomics pmuv3 rcpc2 spe sve2 v9a",
    ),
    (
        "cortex-a720 cortex-a720ae cortex-a725 cortex-x4 cortex-x925",
        "ecv fcma fhm flagm2 frintts lse2 mte outline-atomics pmuv3 rcpc2 spe sve2 v9.2a",
    ),
    (
        "cortex-a78 cortex-a78ae cortex-x1 neoverse-n1",
        "aes dotprod fp16 outline-atomics pmuv3 rcpc sha2 spe ssbs v8.2a",
    ),
    (
        "cortex-a78c",
        "aes dotprod flagm fp16 outline-atomics paca pacg pmuv3 rcpc sha2 spe ssbs v8.2a",
    ),
    (
        "cortex-r82 cortex-r82ae",
        "crc dit dotprod dpb2 fcma fhm flagm jsconv lse outline-atomics paca pacg pan pmuv3 \
         ras rcpc2 rdm sb ssbs",
    ),
    (
        "cortex-x1c",
        "aes dotprod flagm fp16 lse2 outline-atomics paca pacg pmuv3 rcpc2 sha2 spe ssbs \
         v8.2a",
    ),
    (
        "exynos-m4 exynos-m5",
        "aes dotprod fp16 outline-atomics pmuv3 sha2 v8.2a",
    ),
    ("falkor", "aes crc outline-atomics pmuv3 rdm sha2"),
    (
        "fujitsu-monaka",
        "aes ecv fcma fhm flagm2 fp8dot2 frintts lse2 outline-atomics pmuv3 rand rcpc2 sha3 \
         sm4 sve2 v9.3a",
    ),
    (
        "gb10",
        "aes ecv fcma fhm flagm2 frintts lse2 mte outline-atomics pmuv3 rcpc2 sha3 sm4 spe \
         sve2 v9.2a",
    ),
    ("generic", "neon outline-atomics"),
    (
        "grace",
        "aes bf16 fcma fhm flagm2 frintts i8mm lse2 mte outline-atomics pmuv3 rcpc2 sha3 sm4 \
         spe sve2 v9a",
    ),
    (
        "hip12",
        "aes ecv fcma fhm flagm2 frintts hbc lse2 outline-atomics pmuv3 rand rcpc3 sha3 sm4 \
         spe sve2 v8.7a",
    ),
    (
        "neoverse-512tvb neoverse-v1",
        "aes bf16 dpb2 fcma fhm i8mm lse2 outline-atomics pmuv3 rand rcpc2 sha3 sm4 spe ssbs \
         sve v8.4a",
    ),
    (
        "neoverse-n3 neoverse-v3 neoverse-v3ae",
        "ecv fcma fhm flagm2 frintts lse2 mte outline-atomics pmuv3 rand rcpc2 spe sve2 v9.2a",
    ),
    (
        "neoverse-v2",
        "bf16 fcma fhm flagm2 frintts i8mm lse2 mte outline-atomics pmuv3 rand rcpc2 spe sve2 \
         v9a",
    ),
    (
        "olympus rigel",
        "aes ecv fcma fhm flagm2 fp8dot2 frintts lse2 mte outline-atomics pmuv3 rand rcpc2 \
         sha3 sm4 spe sve2 v9.2a",
    ),
    (
        "oryon-1",
        "aes ecv fcma fhm flagm2 frintts lse2 outline-atomics pmuv3 rand rcpc2 sha3 sm4 spe \
         v8.6a",
    ),
    (
        "saphira",
        "aes fcma lse2 outline-atomics pmuv3 rcpc2 sha2 spe v8.4a",
    ),
    ("thunderx2t99", "aes outline-atomics sha2 v8.1a"),
    ("thunderx3t110", "aes fcma outline-atomics pmuv3 sha2 v8.3a"),
    (
        "tsv110",
        "aes dotprod fcma fhm jsconv outline-atomics pmuv3 sha2 spe v8.2a",
    ),
];

/// What LLVM calls the processors of WebAssembly.
const WASM: &[Processors] = &[
    (
        "bleeding-edge",
        "atomics bulk-memory exception-handling extended-const gc multivalue mutable-globals \
         nontrapping-fptoint reference-types relaxed-simd sign-ext tail-call",
    ),
    (
        "generic",
        "bulk-memory multivalue mutable-globals nontrapping-fptoint reference-types sign-ext",
    ),
    (
        "lime1",
        "extended-const multivalue mutable-globals nontrapping-fptoint sign-ext",
    ),
    ("mvp", ""),
];
#[cfg(test)]
mod tests {
    use super::*;

    fn asked(platform: Platform, words: &str) -> Result<(Features, Vec<Doubt>), Refusal> {
        let words: Vec<&str> = words.split(',').collect();
        changed(platform, Table::of(platform).usual(), &words)
    }

    #[test]
    fn every_processor_has_known_features() {
        for platform in Platform::ALL {
            let table = Table::of(platform);
            let usual = match platform {
                Platform::X86_64Linux | Platform::X86_64Windows => "x86-64",
                Platform::AArch64Linux | Platform::Wasm32Wasi | Platform::Wasm32Unknown => {
                    "generic"
                }
                Platform::X86_64MacOS => "penryn",
                Platform::AArch64MacOS => "apple-m1",
            };
            assert_eq!(processor(platform, usual), Some(table.usual()));
            for (names, features) in [X86, AARCH64, WASM][platform.processor() as usize] {
                for feature in features.split_whitespace() {
                    assert!(table.index(feature).is_some(), "{names}: {feature}");
                }
                let first = names.split(' ').next().unwrap();
                assert!(processor(platform, first).is_some());
            }
        }
        assert_eq!(processor(Platform::X86_64Linux, "i686"), None);
        let least = processor(Platform::Wasm32Wasi, "mvp").unwrap();
        assert_eq!(least, Features::EMPTY);
    }

    #[test]
    fn a_feature_brings_what_it_implies_and_takes_what_implies_it() {
        let x86 = Platform::X86_64Linux;
        let table = Table::of(x86);
        let (set, doubts) = asked(x86, "+avx2,fma,,+avx512f").unwrap();
        assert!(table.has(set, "sse4.2") && table.has(set, "avx"));
        assert_eq!(doubts, [Doubt::Prefix("fma".to_owned())]);
        let (set, _) = asked(x86, "+avx512vl,-avx").unwrap();
        assert!(table.has(set, "sse4.2") && !table.has(set, "avx2"));
        assert!(!table.has(set, "avx512f") && !table.has(set, "avx512vl"));
    }

    #[test]
    fn what_code_needs_stays() {
        let x86 = Platform::X86_64Linux;
        assert_eq!(asked(x86, "-sse2"), Err(Refusal::Needed("sse2")));
        assert_eq!(asked(x86, "-sse,+sse2").unwrap().0, Table::of(x86).usual());
        let arm = Platform::AArch64Linux;
        assert_eq!(asked(arm, "-neon"), Err(Refusal::Needed("neon")));
        assert_eq!(asked(arm, "+paca"), Err(Refusal::Tied("paca", "pacg")));
        assert!(asked(arm, "+pacg,+paca").is_ok());
        let wasm = Platform::Wasm32Wasi;
        assert_eq!(
            asked(wasm, "+atomics"),
            Err(Refusal::Unsupported("atomics"))
        );
        let unknown = Refusal::Unknown("soft-float".to_owned());
        assert_eq!(asked(x86, "+soft-float"), Err(unknown));
    }
}
