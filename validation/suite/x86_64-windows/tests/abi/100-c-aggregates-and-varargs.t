// The x64 calling convention from C: aggregates of each size, mixed scalars, varargs and a function pointer.
// <stdarg.h> by hand.
typedef __builtin_va_list va_list;
#define va_start(l, n) __builtin_va_start(l, n)
#define va_arg(l, t) __builtin_va_arg(l, t)
#define va_copy(m, l) __builtin_va_copy(m, l)
#define va_end(l) __builtin_va_end(l)
typedef struct { char a; } S1; typedef struct { short a, b; } S4; typedef struct { int a, b; } S8; typedef struct { float x, y; } F8;
typedef struct { char a[3]; } S3; typedef struct { int a, b, c; } S12; typedef struct { long long a, b; } S16; typedef struct { double a, b, c; } D24;
#define F(n) n##_CALLEE
#ifdef CALLEE
int f1(S1 a, S4 b, S8 c, F8 d, S3 e, S12 f, S16 g, D24 h) { int r = a.a + b.a*2 + b.b*3 + c.a*4 + c.b*5 + (int)(d.x*6 + d.y*7) + e.a[2]*8 + f.c*9 + (int)g.b*10 + (int)h.c*11; f.c = 0; g.b = 0; return r; }
S1 r1(int i) { S1 s = { (char)i }; return s; } S8 r8(int i) { S8 s = { i, i+1 }; return s; } F8 rf(int i) { F8 s = { i, i+1 }; return s; }
S3 r3(int i) { S3 s = {{ (char)i, 2, (char)(i+2) }}; return s; } S12 r12(int i, double d) { S12 s = { i, (int)d, i+2 }; return s; } D24 r24(float f, int i) { D24 s = { f, i, f+i }; return s; }
double mix(double a, int b, float c, long long d, double e, float f, unsigned char g) { return a + b*2 + c*3 + d*4 + e*5 + f*6 + g*7; }
long long va(int n, ...) { va_list l, m; long long r = 0; va_start(l, n); va_copy(m, l); for (int i = 0; i < n; i++) { r = r*3 + va_arg(l, int); r += (long long)(va_arg(l, double)*2); r += va_arg(l, S16).b; r += va_arg(l, S8).b; r += va_arg(l, long long); } r += va_arg(m, int); va_end(l); va_end(m); return r; }
int (*fp(void))(S8, S12) { extern int g2(S8, S12); return g2; } int g2(S8 a, S12 b) { return a.b*100 + b.b; }
#else
int f1(S1 a, S4 b, S8 c, F8 d, S3 e, S12 f, S16 g, D24 h); S1 r1(int); S8 r8(int); F8 rf(int); S3 r3(int); S12 r12(int, double); D24 r24(float, int);
double mix(double, int, float, long long, double, float, unsigned char); long long va(int n, ...); int (*fp(void))(S8, S12); int printf(const char*, ...);
int main(void) { S1 a = {1}; S4 b = {2,3}; S8 c = {4,5}; F8 d = {6,7}; S3 e = {{8,9,10}}; S12 f = {11,12,13}; S16 g = {14,15}; D24 h = {16,17,18};
 int r = f1(a,b,c,d,e,f,g,h); printf("%d %d %d\n", r, f.c, (int)g.b);
 printf("%d %d %g %d %d %d %g\n", r1(5).a, r8(6).b, rf(7).y, r3(8).a[2], r12(9, 3.5).b, r12(9, 3.5).c, r24(1.5f, 4).c);
 printf("%g\n", mix(1.5, 2, 3.5f, 4, 5.5, 6.5f, 200)); printf("%lld\n", va(2, 1, 2.5, g, c, 7LL, 3, 4.5, g, c, 9LL)); printf("%d %s %c %lld\n", fp()(c, f), "str", 'x', -5LL); return 0; }
#endif
