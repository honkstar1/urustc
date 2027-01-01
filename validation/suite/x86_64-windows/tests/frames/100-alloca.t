// Frames whose size varies: alloca and variable length arrays, with calls below the block.
#ifdef CALLEE
void *memset(void *, int, unsigned long long);
void *_alloca(unsigned long long);
typedef struct { long long a, b, c; } T;
__declspec(noinline) long long many(long long a, long long b, long long c, long long d, long long e, long long f, long long g, T t) { return a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6 + g * 7 + t.c; }
long long al(int n, int k) { char *p = __builtin_alloca(n); memset(p, k, n); T t = { 1, 2, 3 }; long long r = many(1, 2, 3, 4, 5, 6, 7, t); return r + p[0] + p[n - 1]; }
long long ms(int n) { int *p = _alloca(n * sizeof *p); for (int i = 0; i < n; i++) p[i] = i; long long s = 0; for (int i = 0; i < n; i++) s += p[i]; return s; }
long long vla(int n, int m) { long long s = 0; for (int k = 1; k <= m; k++) { int a[n + k]; for (int i = 0; i < n + k; i++) a[i] = i * k; s += many(a[0], a[1], a[2], a[3], a[n], a[n + k - 1], k, (T){ 0, 0, a[n / 2] }); } return s; }
long long loop(int n) { char *head = 0; long long s = 0; for (int i = 0; i < n; i++) { char *q = __builtin_alloca(1000 + i); q[0] = (char)i; q[999 + i] = 1; s += q[0] + q[999 + i]; head = q; } return s + head[0]; }
double fp(int n, double x, double y, float z) { double *p = __builtin_alloca(n * sizeof *p); double u = x * 2, v = y * 3, w = z * 5; for (int i = 0; i < n; i++) p[i] = many(i, 0, 0, 0, 0, 0, 0, (T){0}) * x + u; double s = 0; for (int i = 0; i < n; i++) s += p[i]; return s + u + v + w; }
int zero(int n) { char *p = __builtin_alloca(n); int m = many(0, 0, 0, 0, 0, 0, 0, (T){0}); return p != 0 && m == 0; }
int fixed(int n) { volatile char big[10000]; big[0] = 3; big[9999] = 4; volatile char *p = __builtin_alloca(n); p[0] = 5; p[n - 1] = 6; return big[0] + big[9999] + p[0] + p[n - 1]; }
int aligned(int n) { __declspec(align(64)) char a[64]; char *p = __builtin_alloca(n); a[0] = 1; p[0] = 2; return (int)((unsigned long long)a % 64) * 1000 + (int)((unsigned long long)p % 16) * 100 + a[0] + p[0]; }
int va(int n, ...) { __builtin_va_list l; __builtin_va_start(l, n); int *p = __builtin_alloca(n * sizeof *p); for (int i = 0; i < n; i++) p[i] = __builtin_va_arg(l, int); __builtin_va_end(l); int s = 0; for (int i = 0; i < n; i++) s = s * 10 + p[i]; return s; }
#else
int printf(const char *, ...);
long long al(int, int); long long ms(int); long long vla(int, int); long long loop(int); double fp(int, double, double, float); int zero(int); int fixed(int); int aligned(int); int va(int, ...);
int main(void) { printf("%lld %lld %lld %lld %lld\n", al(10, 1), al(100000, 2), ms(3000), vla(10, 5), loop(500));
  printf("%g %d %d %d %d\n", fp(300, 1.5, 2.5, 3.5f), zero(33), fixed(5000), aligned(100), va(5, 1, 2, 3, 4, 5)); return 0; }
#endif
