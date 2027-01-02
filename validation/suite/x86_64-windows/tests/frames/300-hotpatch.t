// With -fms-hotpatch every function starts with an instruction of at least
// two bytes, which a patcher can replace with a short jump.

extern "C" int printf(const char *, ...);

#ifdef CALLEE
static int counter;
__declspec(noinline) void empty() {}
__declspec(noinline) int leaf() { return 1; }
__declspec(noinline) int calls(int x) { return leaf() + x + ++counter; }
__declspec(noinline) void spin(volatile int *flag) {
    while (!*flag) {
    }
}
#else
void empty();
int leaf();
int calls(int);
void spin(volatile int *);

// Whether the function starts with no one-byte instruction: push, nop, ret,
// int3 or another.
static bool long_start(const void *function) {
    unsigned char first = *static_cast<const unsigned char *>(function);
    return !((first >= 0x50 && first <= 0x5f) || (first >= 0x90 && first <= 0x99) ||
             first == 0xc3 || first == 0xc9 || first == 0xcc);
}

int main() {
    volatile int flag = 1;
    spin(&flag);
    empty();
    printf("%d\n", calls(2));
    printf("%d %d %d %d\n", long_start((const void *)&empty),
           long_start((const void *)&leaf), long_start((const void *)&calls),
           long_start((const void *)&spin));
    return 0;
}
#endif
