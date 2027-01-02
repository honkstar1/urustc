// Instructions on integers that VEX begins: they pick, clear and gather bits.
// The driver prints their bytes, and the host's assembler has to agree.
#define INSTRUCTIONS(one)                                                      \
    /* The last operand may be in memory. */                                   \
    one("andn eax, ebx, ecx") one("pext r15, r14, r13")                        \
    one("pdep rax, rbx, qword ptr [r12]") one("mulx r9, r10, [rsp + 8]")       \
    /* The one in the middle may be. */                                        \
    one("bzhi rax, [rdi], r9") one("bextr eax, ebx, ecx")                      \
    one("shlx r9d, dword ptr [rdi + rcx*4], r10d") one("sarx rax, rbx, rcx")   \
    one("rorx rax, [rdi], 63")                                                 \
    /* One source. ModRM.reg is a part of the opcode. */                       \
    one("blsr r9, [r10]") one("blsi eax, ebx") one("blsmsk r9d, r14d")

#ifndef DRIVER
// Each instruction stands after its length.
#define ENCODE(text) ".byte 3f - 2f\n2: " text "\n3:\n"
asm(".intel_syntax noprefix\n"
    ".section .rodata\n"
    ".globl encodings\n"
    "encodings:\n" INSTRUCTIONS(ENCODE) ".text\n.att_syntax\n");
#endif
