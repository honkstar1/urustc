// Pointers to member functions in Microsoft's representation: sizes, calls, virtual calls through thunks, null, comparison, conversions, statics.
extern "C" int printf(const char*, ...);
struct A { int a; int f(int x) { return a + x; } virtual int v(int x) { return a * 10 + x; } virtual int w(int x) { return x - a; } };
struct B { int b; int g(int x) { return b + x * 2; } };
struct C : A, B { int c; int h(int x) { return c + x; } int v(int x) override { return c * 100 + x; } };
struct S { int s; int g(int x) { return s - x; } };
using FA = int (A::*)(int);
using FB = int (B::*)(int);
using FC = int (C::*)(int);
using FS = int (S::*)(int);
struct Pack { int t; FS s; FC c; };
struct Picker { int base; FC pick(int i, int j); FS pickS(int i); virtual FC next(int i); };
using M = FC (Picker::*)(int, int);
extern "C" {
FS pickS(int i); FA pickA(int i); FC pickC(int i); FC widen(FB p); FC widenA(FA p); FB narrow(FC p); Pack pack(int i);
int callC(C* o, FC p, int x); M picker(); int callS(S o, FS p, int x); extern FC table[4];
}
#ifdef CALLEE
FS pickS(int i) { return i ? &S::g : nullptr; }
FC Picker::pick(int i, int j) { return pickC(i + j + base); }
FS Picker::pickS(int i) { return ::pickS(i + base); }
FC Picker::next(int i) { return pickC(i + 1); }
M picker() { return &Picker::pick; }
FA pickA(int i) { return i == 0 ? nullptr : i == 1 ? &A::f : i == 2 ? &A::v : &A::w; }
FC pickC(int i) { switch (i) { case 0: return nullptr; case 1: return &C::h; case 2: return &C::f; case 3: return &C::g; default: return &C::v; } }
FC widen(FB p) { return p; }
FC widenA(FA p) { return p; }
FB narrow(FC p) { return static_cast<FB>(p); }
Pack pack(int i) { return {i, pickS(i), pickC(i)}; }
int callC(C* o, FC p, int x) { return (o->*p)(x); }
int callS(S o, FS p, int x) { return (o.*p)(x); }
FC table[4] = {&C::g, &C::h, nullptr, &C::v};
#else
template <FC P> int with(C& o, int x) { return (o.*P)(x); }
int main() {
  printf("%d %d %d %d\n", (int)sizeof(FA), (int)sizeof(FC), (int)sizeof(FS), (int)sizeof(Pack));
  C c; c.a = 1; c.b = 2; c.c = 3; S s{50};
  for (int i = 1; i < 5; ++i) printf("C %d %d %d\n", (c.*pickC(i))(4), callC(&c, pickC(i), 5), pickC(i) == pickC(i));
  A& a = c; A plain; plain.a = 4;
  for (int i = 1; i < 4; ++i) printf("A %d %d %d\n", (a.*pickA(i))(6), (plain.*pickA(i))(6), (c.*widenA(pickA(i)))(2));
  printf("S %d %d\n", callS(s, pickS(1), 8), (s.*pickS(1))(9));
  printf("null %d %d %d %d %d\n", !pickS(0), !pickA(0), !pickC(0), pickC(0) == nullptr, widen(nullptr) == nullptr);
  printf("bool %d %d %d\n", pickS(1) ? 1 : 0, (bool)pickC(2), pickA(1) != nullptr);
  printf("eq %d %d %d %d\n", pickC(1) == pickC(1), pickC(1) == pickC(2), pickC(1) != pickC(3), widen(&B::g) == pickC(3));
  printf("conv %d %d\n", (c.*widen(&B::g))(1), (static_cast<B&>(c).*narrow(widen(&B::g)))(2));
  Pack p = pack(3); printf("pack %d %d %d\n", p.t, (s.*p.s)(1), (c.*p.c)(1));
  for (int i = 0; i < 4; ++i) if (table[i]) printf("t %d\n", (c.*table[i])(10)); else printf("t null\n");
  Picker z; z.base = 1; Picker* q = &z;
  printf("member %d %d %d %d\n", (c.*z.pick(1, 1))(2), (s.*z.pickS(0))(3), (c.*(q->*picker())(2, 1))(4), (c.*q->next(1))(5));
  static constexpr FC k = &C::g;
  printf("k %d %d %d\n", (c.*k)(1), with<&C::h>(c, 2), with<&C::v>(c, 3));
  return 0;
}
#endif
