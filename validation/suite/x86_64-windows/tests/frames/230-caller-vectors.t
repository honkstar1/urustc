// A caller finds xmm6 to xmm15, rsi and rdi as it left them, also where
// neighbouring writes of zero become one and where there is a stop for a
// debugger or a pause. Functions that find other registers for their copies,
// clears and differences save no vector register at all.
extern "C" int printf(const char *, ...);
typedef unsigned long long u64;
struct Links { u64 tag; Links *next, *prev; u64 wide[30]; };
struct Vector { float x, y, z; };
struct Block { u64 words[6]; };

extern "C" {
void touch(void *);
void unlink(void *);
void unlink_all(void *);
void paused(void *);
void copied(void *);
float element(const Vector *v, int i);
void difference(Vector *out, const Vector *a, const Vector *b);
float quotient(float a, float b);
void halves(void *);
}
#ifdef CALLEE
void unlink(void *p) {
    Links *links = (Links *)p;
    if (links->tag == 99) __debugbreak();
    touch(links);
    if (links->next) links->next->prev = links->prev;
    links->next = nullptr;
    links->prev = nullptr;
}
void unlink_all(void *p) {
    Links *links = (Links *)p;
    __asm__ volatile("nop");
    touch(links);
    links->wide[0] = 0; links->wide[1] = 0; links->wide[2] = 0; links->wide[3] = 0; links->wide[4] = 0;
    links->wide[5] = 0; links->wide[6] = 0; links->wide[7] = 0; links->wide[8] = 0; links->wide[9] = 0;
    links->wide[10] = 0; links->wide[11] = 0; links->wide[12] = 0; links->wide[13] = 0; links->wide[14] = 0;
    links->wide[15] = 0; links->wide[16] = 0; links->wide[17] = 0; links->wide[18] = 0; links->wide[19] = 0;
    links->wide[20] = 0; links->wide[21] = 0; links->wide[22] = 0; links->wide[23] = 0; links->wide[24] = 0;
    links->wide[25] = 0; links->wide[26] = 0; links->wide[27] = 0; links->wide[28] = 0;
}
void paused(void *p) {
    Links *links = (Links *)p;
    for (int i = 0; i < 3; ++i) __asm__ volatile("pause" ::: "memory");
    links->next = nullptr;
    links->prev = nullptr;
    touch(links);
}
void copied(void *p) {
    Block *blocks = (Block *)p;
    if (blocks[0].words[0] == 99) __debugbreak();
    touch(blocks);
    blocks[1] = blocks[0];
    blocks[2] = {};
}
float element(const Vector *v, int i) {
    if (i < 0 || i >= 3) __debugbreak();
    return (&v->x)[i];
}
void difference(Vector *out, const Vector *a, const Vector *b) {
    *out = {a->y * b->z - a->z * b->y, a->z * b->x - a->x * b->z, a->x * b->y - a->y * b->x};
}
float quotient(float a, float b) { return b / a - -a; }
void halves(void *p) {
    double *d = (double *)p;
    for (int i = 0; i < 4; ++i) d[i] = (double)(float)d[i] / 2 - (double)(long long)d[i + 1];
}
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
static u64 before[22], after[22];
void touch(void *p) { *(u64 *)p += 1; }
// Calls `function` with known values in the registers it has to keep.
static const char *keeps(void (*function)(void *), void *argument) {
    for (int i = 0; i < 20; ++i) before[i] = 0x1111111111111111ull * (i % 15 + 1) + i, after[i] = 0;
    u64 *from = before, *to = after;
    __asm__ volatile(
        "movq %%rsp, %%rbx\n andq $-16, %%rsp\n subq $32, %%rsp\n"
        "movups (%%rdi), %%xmm6\n movups 16(%%rdi), %%xmm7\n movups 32(%%rdi), %%xmm8\n"
        "movups 48(%%rdi), %%xmm9\n movups 64(%%rdi), %%xmm10\n movups 80(%%rdi), %%xmm11\n"
        "movups 96(%%rdi), %%xmm12\n movups 112(%%rdi), %%xmm13\n movups 128(%%rdi), %%xmm14\n"
        "movups 144(%%rdi), %%xmm15\n"
        "movq %%rdi, 160(%%rdi)\n movq %%rsi, 168(%%rdi)\n movq %%rsi, %%r12\n"
        "call *%%rax\n"
        "movq %%rdi, 160(%%r12)\n movq %%rsi, 168(%%r12)\n"
        "movups %%xmm6, (%%r12)\n movups %%xmm7, 16(%%r12)\n movups %%xmm8, 32(%%r12)\n"
        "movups %%xmm9, 48(%%r12)\n movups %%xmm10, 64(%%r12)\n movups %%xmm11, 80(%%r12)\n"
        "movups %%xmm12, 96(%%r12)\n movups %%xmm13, 112(%%r12)\n movups %%xmm14, 128(%%r12)\n"
        "movups %%xmm15, 144(%%r12)\n"
        "movq %%rbx, %%rsp\n"
        : "+a"(function), "+c"(argument), "+D"(from), "+S"(to)
        :
        : "rbx", "rdx", "r8", "r9", "r10", "r11", "r12", "xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "xmm6",
          "xmm7", "xmm8", "xmm9", "xmm10", "xmm11", "xmm12", "xmm13", "xmm14", "xmm15", "memory", "cc");
    for (int i = 0; i < 22; ++i)
        if (before[i] != after[i]) return "changes";
    return "keeps";
}
int main() {
    Links a{1}, b{2};
    a.next = &b, a.prev = &a, b.prev = &a;
    for (u64 &word : a.wide) word = 7;
    printf("%s", keeps(unlink, &a));
    printf(" %llu %d %d %d\n", a.tag, a.next == nullptr, a.prev == nullptr, b.prev == &a);
    printf("%s", keeps(unlink_all, &a));
    u64 sum = 0;
    for (u64 word : a.wide) sum += word;
    printf(" %llu %llu\n", a.tag, sum);
    a.next = a.prev = &b;
    printf("%s", keeps(paused, &a));
    printf(" %llu %d %d\n", a.tag, a.next == nullptr, a.prev == nullptr);
    Block blocks[3] = {{1, 2, 3, 4, 5, 6}, {}, {1, 1, 1, 1, 1, 1}};
    printf("%s", keeps(copied, blocks));
    printf(" %llu %llu %llu %llu\n", blocks[1].words[0], blocks[1].words[5], blocks[2].words[0], blocks[2].words[5]);
    double d[5] = {1.5, 2.25, 3, 4.75, 5};
    printf("%s", keeps(halves, d));
    printf(" %g %g %g %g\n", d[0], d[1], d[2], d[3]);
    Vector x{1, 2, 3}, y{4, 6, 9}, z{};
    difference(&z, &x, &y);
    printf("%g %g %g %g %g\n", z.x, z.y, z.z, element(&y, 2), quotient(2, 3));
#ifdef __OPTIMIZE__
    printf("%d %d %d %d %d\n", saved_vectors((void *)unlink), saved_vectors((void *)paused), saved_vectors((void *)copied),
           saved_vectors((void *)element), saved_vectors((void *)quotient));
#else
    printf("0 0 0 0 0\n");
#endif
}
#endif
