// Members that designators skip, in lists that make temporaries.
extern "C" int printf(const char*, ...);
struct I { int a; int b; int c; };
struct S { S(int v = 7) : v(v) {} ~S() {} int v; };
struct M { int a; S s; int c; };
struct N { int q; I i; int r; };
struct B { int a : 4; int b : 4; int c : 8; };
void gi(I&& i); void gm(M&& m); void gn(N&& n); void gb(B&& b); int id(int x);
#ifdef CALLEE
void gi(I&& i) { printf("%d %d %d\n", i.a, i.b, i.c); }
void gm(M&& m) { printf("%d %d %d\n", m.a, m.s.v, m.c); }
void gn(N&& n) { printf("%d %d %d %d %d\n", n.q, n.i.a, n.i.b, n.i.c, n.r); }
void gb(B&& b) { printf("%d %d %d\n", b.a, b.b, b.c); }
int id(int x) { return x; }
#else
int main() {
  gi({.a = id(1), .c = id(3)}); gi(I{.b = id(2)}); gi(I{.c = id(3)});
  gm({.a = id(1), .c = id(3)}); gm({.c = id(3)}); gm(M{.s = id(4)});
  gn({.i = {.b = id(5)}, .r = id(9)}); gb({.a = id(1), .c = id(3)});
  I arr[2] = {{.c = id(4)}, {.b = id(6)}}; gi(static_cast<I&&>(arr[0])); gi(static_cast<I&&>(arr[1]));
}
#endif
