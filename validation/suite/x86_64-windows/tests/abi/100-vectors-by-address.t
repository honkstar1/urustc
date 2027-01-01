// A vector of 16 bytes or more is passed by the address of a copy, wherever
// the argument stands, and comes back in XMM0.
extern "C" int printf(const char*, ...);
typedef double D2 __attribute__((vector_size(16)));
typedef double D2u __attribute__((vector_size(16), aligned(1)));
typedef float F4 __attribute__((vector_size(16)));
typedef int I4 __attribute__((vector_size(16)));
struct Quad { D2 xy, zw; };
struct Host; typedef int (Host::*Member)(int);
struct Pair { Member first; int second; };
struct Box { D2 at; D2 moved(D2 by, double scale); static F4 pick(bool first, F4 a, F4 b); virtual I4 last(int, int, int, int, I4 v) { return v; } };
void put(double* p, D2 v);
void twice(double* p, D2 v, double* q);
D2 same(D2 v);
D2 sum(D2 a, int k, D2 b, D2 c, D2 d, double e, D2 f);
Quad join(D2 a, D2 b);
D2 through(D2 (*f)(D2), D2 v);
D2 changed(D2 v);
Pair pair(Member m, int k);
#ifdef CALLEE
void put(double* p, D2 v) { *(D2u*)p = v; }
void twice(double* p, D2 v, double* q) { *(D2u*)p = v; *(D2u*)q = v + v; }
D2 same(D2 v) { return v; }
D2 sum(D2 a, int k, D2 b, D2 c, D2 d, double e, D2 f) { return a * (double)k + b + c + d * e + f; }
Quad join(D2 a, D2 b) { return {a, b}; }
D2 through(D2 (*f)(D2), D2 v) { return f(v + 1.0); }
D2 changed(D2 v) { v[0] = 9; return v; }
Pair pair(Member m, int k) { return {m, k}; }
D2 Box::moved(D2 by, double scale) { return at + by * scale; }
F4 Box::pick(bool first, F4 a, F4 b) { return first ? a : b; }
#else
struct Host { int x; int add(int k) { return x + k; } };
static D2 half(D2 v) { return v / 2.0; }
static void show(const char* name, D2 v) { double a[2]; put(a, v); printf("%s %g %g\n", name, a[0], a[1]); }
int main() {
  volatile double one = 1, two = 2;
  D2 a = {one, two}, b = {3, 4};
  double x[2], y[2];
  show("put", a);
  twice(x, b, y); printf("twice %g %g %g %g\n", x[0], x[1], y[0], y[1]);
  show("same", same(b));
  show("sum", sum(a, 2, b, a, b, 0.5, b));
  Quad q = join(b, a); show("xy", q.xy); show("zw", q.zw);
  show("through", through(half, b)); show("through", through(same, b));
  D2 kept = a; show("changed", changed(kept)); show("kept", kept);
  Box box = {}; box.at = a; show("moved", box.moved(b, 10));
  F4 f = Box::pick(false, F4{1, 2, 3, 4}, F4{5, 6, 7, 8}); printf("pick %g %g %g %g\n", f[0], f[1], f[2], f[3]);
  Pair made = pair(&Host::add, 4); Host host = {3}; printf("pair %d %d\n", (host.*made.first)(5), made.second);
  Box* p = &box; I4 i = p->last(1, 2, 3, 4, I4{5, 6, 7, 8}); printf("last %d %d\n", i[0], i[3]);
  auto inner = [](D2 v, int k) { return v * (double)k; }; show("lambda", inner(a, 3));
  return 0;
}
#endif
