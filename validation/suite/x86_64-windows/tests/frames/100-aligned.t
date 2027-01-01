// Over-aligned locals, alone, in big frames and with a block whose size varies, keep their alignment and the caller's registers.
typedef unsigned long long u64;
#ifdef CALLEE
__declspec(noinline) int use(volatile char *p, int k) { p[0] = (char)k; return p[0]; }
int low(const volatile void *p, int a) { return (int)((u64)p & (a - 1)); }
int a32(int k) { __declspec(align(32)) volatile char v[32]; return low(v, 32) * 1000 + use(v, k); }
int a64(int k, double x) { __declspec(align(64)) volatile char v[64], w[192]; double y = x * 2; int r = use(v, k) + use(w, k + 1); return (low(v, 64) + low(w, 64)) * 1000 + r + (int)y; }
int big(int k) { __declspec(align(64)) volatile char v[600000]; v[599999] = 1; return low(v, 64) * 1000 + use(v, k) + v[599999]; }
int grow(int n, int k) { __declspec(align(64)) volatile char v[64]; volatile char *p = __builtin_alloca(n); int r = use(p, k) + use(v, k + 1); return low(v, 64) * 1000 + r; }
#else
int printf(const char *, ...); int a32(int), a64(int, double), big(int), grow(int, int);
static int rec(int n) { return n ? rec(n - 1) + a32(n) + a64(n, n) + grow(n * 24, n) : big(3); }
int main(void) { printf("%d %d %d %d %d\n", a32(1), a64(2, 1.5), big(3), grow(100, 4), rec(5)); return 0; }
#endif
