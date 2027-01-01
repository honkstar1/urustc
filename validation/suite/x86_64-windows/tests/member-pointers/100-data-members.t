// Pointers to data members in Microsoft's representation: i32 offset, null -1 or, for a polymorphic class, 0.
extern "C" int printf(const char*, ...);
// urc's vtables still name Itanium type information; define it where the linker wants it.
extern "C" __declspec(selectany) void* _ZTVN10__cxxabiv117__class_type_infoE[4] = {};
extern "C" __declspec(selectany) void* _ZTVN10__cxxabiv121__vmi_class_type_infoE[4] = {};
struct A { int a, a2; };
struct B { int b; };
struct C : A, B { int c; };
struct V { virtual void f() {} int v, w; };
struct D : A, V { int d; };
struct E : V, B { int e; };
using DA = int A::*;
using DB = int B::*;
using DC = int C::*;
using DV = int V::*;
using DD = int D::*;
struct Pack { int t; DA a; DV v; DC c; };
struct Zeroed { DA a; int n; DV v; DA more[2]; };
extern "C" {
DA pickA(int i); DC pickC(int i); DV pickV(int i); DC widen(DB p); DB narrow(DC p); DD widenA(DA p); DD widenV(DV p); DA narrowA(DD p); DV narrowV(DD p);
Pack pack(int i); int readC(const C* o, DC p); extern DA tableA[3]; extern DV tableV[3]; extern Zeroed zeroed; void fill(Zeroed* out);
}
#ifdef CALLEE
DA pickA(int i) { return i == 0 ? nullptr : i == 1 ? &A::a : &A::a2; }
DC pickC(int i) { if (i == 2) return &C::b; return i == 0 ? nullptr : i == 1 ? &C::c : static_cast<DC>(&C::a2); }
DV pickV(int i) { return i == 0 ? nullptr : i == 1 ? &V::v : &V::w; }
DC widen(DB p) { return p; }
DB narrow(DC p) { return static_cast<DB>(p); }
DD widenA(DA p) { return p; }
DD widenV(DV p) { return p; }
DA narrowA(DD p) { return static_cast<DA>(p); }
DV narrowV(DD p) { return static_cast<DV>(p); }
Pack pack(int i) { return {i, pickA(i), pickV(i), pickC(i)}; }
int readC(const C* o, DC p) { return p ? o->*p : -100; }
DA tableA[3] = {&A::a2, nullptr, &A::a};
DV tableV[3] = {&V::w, nullptr, &V::v};
Zeroed zeroed;
void fill(Zeroed* out) { Zeroed local = {}; static Zeroed kept{nullptr, 5}; *out = local; out->n = kept.n + (kept.v == nullptr); }
#else
static int raw(const void* p) { int r; __builtin_memcpy(&r, p, 4); return r; }
int main() {
  printf("%d %d %d %d %d\n", (int)sizeof(DA), (int)sizeof(DC), (int)sizeof(DV), (int)sizeof(Pack), (int)sizeof(Zeroed));
  C c; c.a = 1; c.a2 = 2; c.b = 3; c.c = 4; D d; d.a = 5; d.a2 = 6; d.v = 7; d.w = 8; d.d = 9;
  for (int i = 0; i < 4; ++i) { DC p = pickC(i); printf("C %d %d %d\n", raw(&p), readC(&c, p), p == pickC(i)); }
  for (int i = 0; i < 3; ++i) { DA a = pickA(i); DV v = pickV(i); DD x = widenA(a), y = widenV(v); DA a2 = narrowA(x); DV v2 = narrowV(y);
    printf("%d %d %d %d %d %d %d %d\n", raw(&a), raw(&v), raw(&x), raw(&y), raw(&a2), raw(&v2), !a + 2 * !v, (x ? d.*x : -1) + (y ? d.*y : -1) * 100); }
  DB b = narrow(widen(&B::b)); DC w = widen(nullptr);
  printf("%d %d %d %d\n", raw(&b), raw(&w), static_cast<B&>(c).*b, pickC(2) == widen(&B::b));
  Pack p = pack(2); printf("pack %d %d %d %d\n", p.t, raw(&p.a), raw(&p.v), raw(&p.c));
  for (int i = 0; i < 3; ++i) printf("t %d %d\n", raw(&tableA[i]), raw(&tableV[i]));
  Zeroed z; fill(&z); Zeroed local{};
  Zeroed* all[] = {&zeroed, &z, &local};
  for (Zeroed* q : all) printf("z %d %d %d %d %d\n", raw(&q->a), q->n, raw(&q->v), raw(&q->more[0]), raw(&q->more[1]));
  static constexpr DA k = &A::a2; constexpr DV n = nullptr; DV n2 = n;
  printf("k %d %d\n", c.*k, raw(&n2));
  return 0;
}
#endif
