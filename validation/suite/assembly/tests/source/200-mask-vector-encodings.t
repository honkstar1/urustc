// AVX-512 instructions, one or two of each operand layout. Nothing runs them:
// the driver prints their bytes, and the host's assembler has to agree. So the
// test needs no such processor.
#define INSTRUCTIONS(one)                                                      \
    /* Masks alone. The last letter is their width. */                         \
    one("kandnb k1, k2, k3") one("kandd k1, k2, k3") one("korq k7, k6, k5")    \
    one("knotw k1, k2") one("kortestd k3, k4") one("kshiftlq k1, k2, 200")     \
    /* A comparison sets a mask, and may take one. Its kind is a number. */    \
    one("vpcmpud k1{k3}, zmm2, zmm19, 5") one("vcmppd k2, ymm1, [rdi], 9")     \
    one("vcmpsd k2{k1}, xmm1, xmm2, 1") one("vpcmpeqb k1, xmm1, xmm30")        \
    one("vptestnmq k1, zmm1, qword ptr [rdi]{1to8}")                           \
    one("vfpclassps k1, ymm2, 24") one("vpmovm2w zmm1, k5")                    \
    one("vpmovd2m k5, ymm20") one("vpbroadcastmb2q zmm1, k2")                  \
    /* Three vectors, or two vectors and memory. */                            \
    one("vpermt2w zmm1{k1}{z}, zmm2, zmm3") one("vpblendmb ymm1{k2}, ymm2, [rdi]") \
    one("vpmullq zmm17, zmm2, qword ptr [rdi]{1to8}")                          \
    one("vshufi64x2 zmm1, zmm2, zmm3, 78") one("valignd xmm1, xmm2, xmm3, 1")  \
    one("vscalefsd xmm1, xmm2, qword ptr [rdi + 128]")                         \
    /* One operand and a result. Some are wider than the other. */             \
    one("vplzcntd zmm1, zmm2") one("vrndscalepd zmm1{k1}, zmm2, 11")           \
    one("vcvttpd2udq ymm1, zmm2") one("vcvtudq2pd zmm1, ymm2")                 \
    one("vpmovqb xmm1{k1}, zmm2") one("vpmovusdw [rdi + 64]{k1}, zmm2")        \
    one("vbroadcastf64x2 zmm1, [rdi + 32]") one("vpbroadcastb zmm1, eax")      \
    one("vcompressps [rdi + 8]{k1}, zmm2") one("vpexpandq zmm1{k1}{z}, [rdi]") \
    one("vprolq zmm1, zmm2, 7") one("vpsraq zmm1, zmm2, xmm3")                 \
    /* Instructions of AVX in registers, widths and masks that it lacks. */    \
    one("vmovddup zmm1, zmm2") one("vpermilps ymm1{k1}, ymm2, 27")             \
    one("vcvtsi2sd xmm17, xmm1, rax") one("vmovq xmm18, rax")                  \
    /* A displacement of one byte counts elements, parts or whole vectors. */  \
    one("vpaddd zmm1, zmm2, [rdi + 128]") one("vpaddd zmm1, zmm2, [rdi + 68]") \
    one("vpaddd zmm1, zmm2, dword ptr [rdi + 68]{1to16}")

#ifndef DRIVER
// Each instruction stands after its length.
#define ENCODE(text) ".byte 3f - 2f\n2: " text "\n3:\n"
asm(".intel_syntax noprefix\n"
    ".section .rodata\n"
    ".globl encodings\n"
    "encodings:\n" INSTRUCTIONS(ENCODE) ".text\n.att_syntax\n");
#endif
