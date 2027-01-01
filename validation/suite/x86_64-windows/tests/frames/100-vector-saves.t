// A function saves xmm6 to xmm15 only when it writes them: bit counts, byte swaps,
// divisions, atomics and inline assembly with a stack effect do not.
extern "C" int printf(const char *, ...);
typedef unsigned long long u64;

extern "C" {
unsigned bits(unsigned a);
u64 divide(u64 a, u64 b);
long count(volatile long *p);
void fence();
}
#ifdef CALLEE
unsigned bits(unsigned a) { return __builtin_bswap32(a) + __builtin_ctz(a) + __builtin_clz(a); }
u64 divide(u64 a, u64 b) { return a / b + a % b; }
long count(volatile long *p) { return __sync_fetch_and_add(p, 1) + __sync_val_compare_and_swap(p, 6, 2); }
void fence() { __asm__ volatile("lock orl $0,(%%rsp)" ::: "memory"); }
#else
struct Entry { unsigned begin, end, info; };
extern "C" __declspec(dllimport) Entry *RtlLookupFunctionEntry(u64, u64 *, void *);
// The registers that a function's prologue saves as vectors, from its unwind codes.
static int saved_vectors(void *function) {
    u64 base = 0;
    Entry *entry = RtlLookupFunctionEntry((u64)function, &base, nullptr);
    if (!entry) return 0; // A leaf.
    const unsigned char *info = (const unsigned char *)(base + entry->info);
    int saves = 0;
    for (int i = 0; i < info[2];) {
        int op = info[4 + 2 * i + 1] & 15, detail = info[4 + 2 * i + 1] >> 4;
        saves += op == 8 || op == 9;
        i += op == 1 ? (detail ? 3 : 2) : op == 4 || op == 8 ? 2 : op == 5 || op == 9 ? 3 : 1;
    }
    return saves;
}
int main() {
    volatile long n = 5;
    printf("%u %llu %ld", bits(0x01020304), divide(100, 7), count(&n));
    printf(" %ld\n", n);
    fence();
    printf("%d %d %d %d\n", saved_vectors((void *)bits), saved_vectors((void *)divide), saved_vectors((void *)count),
           saved_vectors((void *)fence));
}
#endif
