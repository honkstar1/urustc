// Pointers to virtual member functions of secondary bases: the thunks, the adjustment to the vfptr, conversions and comparison.
extern "C" int printf(const char*, ...);
struct A { int a = 1; virtual int f(int x) { return a + x; } };
struct B { int b = 2; virtual int g(int x) { return b * 10 + x; } virtual int k(int x) { return b * 20 + x; } };
struct C : A, B { int c = 3; int g(int x) override { return c * 100 + x + b; } virtual int h(int x) { return c + x; } };
struct D : C { int d = 4; int k(int x) override { return d * 1000 + x + b; } };
using FB = int (B::*)(int);
using FC = int (C::*)(int);
using FD = int (D::*)(int);
extern "C" { FC pick(int i); FD pickD(int i); FB pickB(int i); int call(C* o, FC p, int x); int callB(B* o, FB p, int x); }
#ifdef CALLEE
FC pick(int i) { switch (i) { case 0: return &C::g; case 1: return &C::k; case 2: return &C::h; case 3: return &C::f; case 4: return static_cast<FC>(&B::g); default: return nullptr; } }
FD pickD(int i) { return i == 0 ? &D::g : i == 1 ? &D::k : &D::h; }
FB pickB(int i) { return i ? &B::k : &B::g; }
int call(C* o, FC p, int x) { return (o->*p)(x); }
int callB(B* o, FB p, int x) { return (o->*p)(x); }
#else
int main() {
  C c; D d; B b;
  printf("size %d %d %d\n", (int)sizeof(FB), (int)sizeof(FC), (int)sizeof(FD));
  for (int i = 0; i < 5; ++i) printf("C %d %d %d\n", (c.*pick(i))(5), call(&d, pick(i), 6), call(&c, pick(i), 7));
  for (int i = 0; i < 3; ++i) printf("D %d %d\n", (d.*pickD(i))(8), call(&d, static_cast<FC>(pickD(i)), 9));
  for (int i = 0; i < 2; ++i) printf("B %d %d %d\n", (static_cast<B&>(c).*pickB(i))(1), callB(&d, pickB(i), 2), callB(&b, pickB(i), 3));
  FC cg = &C::g; FC ck = &C::k; FB bg = &B::g; FB bk = &C::k;
  printf("eq %d %d %d %d %d\n", pick(0) == cg, pick(1) == ck, pickB(0) == bg, pickB(1) == bk, pick(0) == pick(1));
  printf("ne %d %d %d %d\n", pick(2) != &C::h, pickB(0) != &C::k, pick(5) != nullptr, pick(1) != &C::g);
  return 0;
}
#endif
