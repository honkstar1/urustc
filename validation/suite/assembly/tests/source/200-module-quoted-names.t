// A name in quotes may hold any character. It stands where an identifier
// does: as a label, in an address, as the target of a jump and in data.
asm(".data\n"
    ".balign 8\n"
    "\"the data: 1, 2\": .long 41, 7\n"
    "\"a \\\"quoted\\\" pointer\" : .quad \"the data: 1, 2\" + 4\n"
    ".section .rodata\n"
    "plain_number: .long 100\n"
    ".text\n"
    ".globl quoted_first\n"
    "quoted_first:\n"
    "    movl \"the data: 1, 2\"(%rip), %eax\n"
    "    ret\n"
    ".globl \"the second\"\n"
    "\"the second\":\n"
    "    movq \"a \\\"quoted\\\" pointer\"(%rip), %rax\n"
    "    movl (%rax), %eax\n"
    "    ret\n"
    // Quotes change nothing in a name that needs none.
    ".globl quoted_third\n"
    "\"quoted_third\":\n"
    "    call \"quoted_first\"\n"
    "    jmp \"add 100\"\n"
    "    int3\n"
    "\"add 100\": addl \"plain_number\"(%rip), %eax\n"
    "    ret\n"
    ".intel_syntax noprefix\n"
    ".globl quoted_fourth\n"
    "quoted_fourth:\n"
    "    call \"the second\"\n"
    "    lea rdx, \"the data: 1, 2\"[rip]\n"
    "    add eax, [rdx + 4]\n"
    "    add eax, [rip + \"the data: 1, 2\"]\n"
    "    jmp \"add one\"\n"
    "    int3\n"
    "\"add one\": inc eax\n"
    "    ret\n"
    ".att_syntax\n");

// The assembly of a statement has such labels too. `value` is in `eax`.
extern "C" int magnitude(int value)
{
    asm(".intel_syntax noprefix\n"
        "    test eax, eax\n"
        "    jns \"not negative\"\n"
        "    neg eax\n"
        "\"not negative\":\n"
        ".att_syntax" : "+a"(value));
    return value;
}
