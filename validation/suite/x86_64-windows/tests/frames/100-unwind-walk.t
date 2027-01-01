// Windows unwinds through urc's frames: return addresses and the registers a caller keeps.
// The caller half is clang's (.seh directives and __try); it needs the Windows SDK headers.
// The frame of `tail` is not named: a compiler may tail-call out of it.
#ifdef CALLEE
typedef unsigned long long u64;
void check(void); void boom(void); u64 value(u64); double real(double);
#define NI __declspec(noinline)
NI u64 pressure(u64 a) { u64 b = value(a), c = value(b), d = value(c), e = value(d), f = value(e), g = value(f), h = value(g), i = value(h); check(); return a + b + c + d + e + f + g + h + i; }
NI u64 floats(u64 a) { double x = real(a), y = real(x), z = real(y), w = real(z), v = real(w), u = real(v), t = real(u), s = real(t); check(); return (u64)(x + y + z + w + v + u + t + s); }
NI u64 page(u64 a) { volatile char big[5000]; u64 b = value(a), c = value(b); big[0] = (char)b; big[4999] = (char)c; check(); return b + c + big[0] + big[4999] + a; }
NI u64 huge(u64 a) { volatile char big[800000]; u64 b = value(a), c = value(b); double x = real(a), y = real(x); big[0] = (char)b; big[799999] = (char)c; check(); return b + c + big[0] + big[799999] + a + (u64)(x + y); }
NI u64 grows(u64 a) { char *p = __builtin_alloca(a * 100 + 5000); u64 b = value(a), c = value(b); double x = real(a), y = real(x); p[0] = 1; check(); return a + b + c + p[0] + (u64)(x + y); }
NI u64 array(u64 a) { u64 s = 0; for (u64 k = 1; k < 4; k++) { volatile int v[a * k + 3]; v[0] = (int)value(k); check(); s += v[0]; } return s + a; }
NI u64 aligned(u64 a) { __declspec(align(64)) volatile char v[128]; u64 b = value(a); v[0] = (char)b; check(); return b + v[0] + ((u64)v & 63) + a; }
NI u64 both(u64 a) { __declspec(align(32)) volatile char v[64]; char *p = __builtin_alloca(a); u64 b = value(a); v[0] = (char)b; p[0] = 2; check(); return b + v[0] + p[0] + ((u64)v & 31) + a; }
NI u64 late(u64 a) { if (a < 2) return a; u64 b = value(a), c = value(b), d = value(c), e = value(d); check(); return a + b + c + d + e; }
NI u64 tail(u64 a) { u64 b = value(a), c = value(b); value(b + c); return pressure(b + c); }
NI u64 variadic(u64 n, ...) { __builtin_va_list l; __builtin_va_start(l, n); u64 s = 0; for (u64 i = 0; i < n; i++) s += value(__builtin_va_arg(l, u64)); __builtin_va_end(l); check(); return s; }
NI u64 nested(u64 a) { u64 b = value(a), c = value(b), d = value(c); double x = real(a), y = real(x); u64 r = grows(b) + huge(c) + floats(d) + aligned(a) + variadic(3, a, b, c); check(); return r + b + c + d + (u64)(x + y); }
NI u64 faults(u64 a) { u64 b = value(a), c = value(b); double x = real(a), y = real(x); volatile char big[6000]; big[0] = 1; boom(); return b + c + big[0] + (u64)(x + y); }
NI u64 faults_dynamic(u64 a) { u64 b = value(a); volatile char *p = __builtin_alloca(a * 1000); double x = real(a), y = real(x); p[0] = 1; boom(); return b + p[0] + (u64)(x + y); }
NI u64 faults_itself(u64 a) { volatile char *p = __builtin_alloca(a); u64 b = value(a), c = value(b); p[0] = 1; *(volatile int *)(a >> 32) = 1; return b + c + p[0]; }
#else
#include <stdio.h>
#include <windows.h>
typedef unsigned long long u64;
u64 pressure(u64), floats(u64), page(u64), huge(u64), grows(u64), array(u64), aligned(u64), both(u64), late(u64), tail(u64), variadic(u64, ...), nested(u64), faults(u64), faults_dynamic(u64), faults_itself(u64);
__declspec(noinline) u64 value(u64 a) { return a * 3 + 1; }
__declspec(noinline) double real(double a) { return a * 0.5 + 1; }
__declspec(noinline) void boom(void) { *(volatile int *)0 = 1; }
#define V(n) { n, #n }
static struct { void *at; const char *name; } known[] = { V(pressure), V(floats), V(page), V(huge), V(grows), V(array), V(aligned), V(both), V(late), V(variadic), V(nested) };
static int walks, bad;
// tramp(f, a): calls f(a, a, a, a) with a mark in every register that f has to keep.
extern u64 tramp(void *f, u64 a);
extern char tramp_back[];
#define M(n) (0x1111111111111100ull + (n))
__asm__(".intel_syntax noprefix\n.text\n.globl tramp\n.globl tramp_back\n.def tramp; .scl 2; .type 32; .endef\n.seh_proc tramp\ntramp:\n"
"push rbx\n.seh_pushreg rbx\npush rbp\n.seh_pushreg rbp\npush rsi\n.seh_pushreg rsi\npush rdi\n.seh_pushreg rdi\npush r12\n.seh_pushreg r12\npush r13\n.seh_pushreg r13\npush r14\n.seh_pushreg r14\npush r15\n.seh_pushreg r15\n"
"sub rsp, 200\n.seh_stackalloc 200\n"
#define S(x, o) "movaps [rsp+" #o "], " #x "\n.seh_savexmm " #x ", " #o "\n"
S(xmm6, 32) S(xmm7, 48) S(xmm8, 64) S(xmm9, 80) S(xmm10, 96) S(xmm11, 112) S(xmm12, 128) S(xmm13, 144) S(xmm14, 160) S(xmm15, 176)
".seh_endprologue\n"
"movabs rbx, 0x1111111111111103\nmovabs rbp, 0x1111111111111105\nmovabs rsi, 0x1111111111111106\nmovabs rdi, 0x1111111111111107\nmovabs r12, 0x111111111111110c\nmovabs r13, 0x111111111111110d\nmovabs r14, 0x111111111111110e\nmovabs r15, 0x111111111111110f\n"
"movq xmm6, rbx\nmovq xmm7, rbp\nmovq xmm8, rsi\nmovq xmm9, rdi\nmovq xmm10, r12\nmovq xmm11, r13\nmovq xmm12, r14\nmovq xmm13, r15\nmovq xmm14, rbx\nmovq xmm15, rbp\n"
"mov rax, rcx\nmov rcx, rdx\nmov r8, rdx\nmov r9, rdx\ncall rax\ntramp_back:\n"
#define R(x, o) "movaps " #x ", [rsp+" #o "]\n"
R(xmm6, 32) R(xmm7, 48) R(xmm8, 64) R(xmm9, 80) R(xmm10, 96) R(xmm11, 112) R(xmm12, 128) R(xmm13, 144) R(xmm14, 160) R(xmm15, 176)
"add rsp, 200\npop r15\npop r14\npop r13\npop r12\npop rdi\npop rsi\npop rbp\npop rbx\nret\n.seh_endproc\n.att_syntax\n");
static int marks(const CONTEXT *c) {
  static const int of_xmm[10] = { 3, 5, 6, 7, 12, 13, 14, 15, 3, 5 };
  int wrong = (c->Rbx != M(3)) | (c->Rbp != M(5)) << 1 | (c->Rsi != M(6)) << 2 | (c->Rdi != M(7)) << 3 | (c->R12 != M(12)) << 4 | (c->R13 != M(13)) << 5 | (c->R14 != M(14)) << 6 | (c->R15 != M(15)) << 7;
  const M128A *x = &c->Xmm6;
  for (int i = 0; i < 10; i++) if (x[i].Low != M(of_xmm[i])) wrong |= 1 << (8 + i);
  return wrong;
}
__declspec(noinline) void check(void) {
  CONTEXT c; RtlCaptureContext(&c);
  printf("walk:");
  for (int depth = 0; depth < 12; depth++) {
    DWORD64 base; PRUNTIME_FUNCTION f = RtlLookupFunctionEntry(c.Rip, &base, 0);
    if (!f) { printf(" no-entry"); break; }
    if (depth && (void *)(base + f->BeginAddress) != (void *)tail) { const char *name = "?"; for (int i = 0; i < (int)(sizeof known / sizeof *known); i++) if ((char *)known[i].at == (char *)(base + f->BeginAddress)) name = known[i].name; printf(" %s", name); }
    void *data; DWORD64 frame;
    RtlVirtualUnwind(0, base, c.Rip, f, &c, &data, &frame, 0);
    if (c.Rip == (DWORD64)tramp_back) { int wrong = marks(&c); printf(" | registers %x\n", wrong); walks++; bad += wrong != 0; return; }
  }
  printf(" | lost\n"); bad++;
}
static void run(const char *name, void *f, u64 a) { u64 r = tramp(f, a); printf("%s %llu\n", name, r); }
static void caught(const char *name, void *f, u64 a) {
  volatile u64 kept = value(a); int seen = 0;
  __try { tramp(f, a); } __except (GetExceptionCode() == EXCEPTION_ACCESS_VIOLATION ? EXCEPTION_EXECUTE_HANDLER : EXCEPTION_CONTINUE_SEARCH) { seen = 1; }
  printf("%s caught %d kept %llu\n", name, seen, kept);
}
int main(void) {
#define RUN(f, a) run(#f, f, a)
  RUN(pressure, 2); RUN(floats, 2); RUN(page, 2); RUN(huge, 2); RUN(grows, 7); RUN(array, 9); RUN(aligned, 3); RUN(both, 40); RUN(late, 1); RUN(late, 5); RUN(tail, 2); RUN(variadic, 3); RUN(nested, 2);
  caught("faults", faults, 2); caught("faults_dynamic", faults_dynamic, 5); caught("faults_itself", faults_itself, 50);
  RUN(nested, 4);
  printf("walks %d bad %d\n", walks, bad);
  return bad != 0;
}
#endif
