// What an instruction of AVX-512 may have beside its operands, and addresses
// with a vector of indices. Nothing runs them: the driver prints their bytes,
// and the host's assembler has to agree. So the test needs no such processor.
#define INSTRUCTIONS(one)                                                      \
    /* A rounding mode takes the bits of the length: 512, or one number. */    \
    one("vaddps zmm1, zmm2, zmm3, {rn-sae}")                                   \
    one("vmulsd xmm1{k2}{z}, xmm2, xmm19, {rz-sae}")                           \
    one("vfmadd213pd zmm1{k1}, zmm2, zmm3, {ru-sae}")                          \
    one("vcvtpd2dq ymm1, zmm2, {rd-sae}")                                      \
    /* It stands before an immediate, and before an integer. */                \
    one("vrndscalepd zmm1, zmm2, {sae}, 11")                                   \
    one("vcmpps k1{k2}, zmm2, zmm3, {sae}, 1")                                 \
    one("vcvtsi2sd xmm1, xmm2, {rn-sae}, rax")                                 \
    one("vcvttsd2usi eax, xmm17, {sae}") one("vucomisd xmm1, xmm2, {sae}")     \
    /* As many lanes as fit both the index and the element. */                 \
    one("vgatherdps zmm1{k1}, [rax + zmm2*4]")                                 \
    one("vgatherdpd zmm17{k1}, [rax + ymm2*8 + 64]")                           \
    one("vpgatherqd ymm1{k1}, [r9 + zmm31*8 + 4]")                             \
    one("vpgatherdd zmm1{k1}, [zmm2*4 + 64]")                                  \
    one("vgatherqps xmm1{k1}, [r13 + xmm2*8]")                                 \
    one("vpscatterdq [rax + ymm2*4 + 8]{k1}, zmm3")                            \
    one("vscatterqpd [rax + ymm20*8]{k7}, ymm3")                               \
    /* Those of AVX2 take their mask from a third vector. */                   \
    one("vgatherdps xmm1, [rax + xmm2*4], xmm3")                               \
    one("vpgatherqq ymm9, [r9 + ymm12*8 + 64], ymm13")                         \
    /* The encoding that is asked for, where both would do. */                 \
    one("vaddps xmm1, xmm2, xmm3") one("{evex} vaddps xmm1, xmm2, xmm3")       \
    one("vpdpbusd xmm1, xmm2, xmm3") one("{vex} vpdpbusd xmm1, xmm2, xmm3")    \
    one("{evex} vmovq xmm1, rax")                                              \
    /* A name that says the number of its comparison. */                       \
    one("vpcmpltd k1, zmm2, zmm3") one("vpcmpnleub k1{k2}, ymm2, [rdi]")       \
    one("vpcmpequq k1, zmm2, qword ptr [rdi]{1to8}")                           \
    one("vfpclasspd k1, qword ptr [rdi]{1to8}, 5")                             \
    one("vprold zmm1, dword ptr [rdi + 8]{1to16}, 5")

#ifndef DRIVER
// Each instruction stands after its length.
#define ENCODE(text) ".byte 3f - 2f\n2: " text "\n3:\n"
asm(".intel_syntax noprefix\n"
    ".section .rodata\n"
    ".globl encodings\n"
    "encodings:\n" INSTRUCTIONS(ENCODE) ".text\n.att_syntax\n");
#endif
