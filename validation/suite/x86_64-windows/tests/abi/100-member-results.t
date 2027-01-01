// A member function's class result goes through a hidden pointer after `this`, and the pointer comes back in RAX.
extern "C" int printf(const char*, ...);
struct Small { int a, b; };
struct Big { long long a, b, c; };
struct Maker {
  virtual Big big(int v, double d, float f, int w, int x) { return {}; }
};
struct Small1 {
  virtual Small small(int v) { return {}; }
};
typedef Big (*Make)(int);
extern "C" {
Maker* maker(); Small1* small1(); Make lambda(); Big free_big(int v);
}
#ifdef CALLEE
// Until vtables are Microsoft's, urc's refer to Itanium type information.
extern "C" { void* _ZTVN10__cxxabiv117__class_type_infoE[4]; void* _ZTVN10__cxxabiv120__si_class_type_infoE[4]; }
struct M : Maker {
  long long base = 100;
  Big big(int v, double d, float f, int w, int x) override {
    if (v < 0) return Big{-1, -2, -3};
    Big r{base + v, (long long)(d + f), w * 10 + x};
    return r;
  }
};
struct S : Small1 {
  int base = 40;
  Small small(int v) override { return {base, v}; }
};
Maker* maker() { static M m; return &m; }
Small1* small1() { static S s; return &s; }
Make lambda() { return [](int v) { return Big{v, v + 1, v + 2}; }; }
Big free_big(int v) { return {v, v, v}; }
#else
struct Local {
  int k = 7;
  Big get(int v) { return {k, v, k + v}; }
  virtual Small vget(int v) { return {k, v}; }
  template <class T> Big tmpl(T v) const { return {k, (long long)v, 0}; }
};
static void show(Big b) { printf("%lld %lld %lld\n", b.a, b.b, b.c); }
int main() {
  Maker* m = maker();
  show(m->big(1, 2.5, 0.5f, 3, 4));
  show(m->big(-1, 0, 0, 0, 0));
  Small s = small1()->small(9);
  printf("%d %d\n", s.a, s.b);
  show(lambda()(5));
  // The slot and a free function, seen as the machine passes them.
  typedef Big* (*Slot)(Maker*, Big*, int, double, float, int, int);
  Big out;
  Big* back = (*(Slot**)m)[0](m, &out, 2, 1.5, 1.5f, 5, 6);
  printf("%d ", back == &out);
  show(out);
  typedef Small* (*Slot1)(Small1*, Small*, int);
  Small so;
  Small1* p = small1();
  Small* sback = (*(Slot1**)p)[0](p, &so, 8);
  printf("%d %d %d\n", sback == &so, so.a, so.b);
  Big* (*raw)(Big*, int) = (Big* (*)(Big*, int))&free_big;
  back = raw(&out, 6);
  printf("%d ", back == &out);
  show(out);
  Local l;
  Local* volatile lp = &l;
  show(lp->get(1));
  Big (Local::*pm)(int) = &Local::get;
  show((lp->*pm)(2));
  Small (Local::*pv)(int) = &Local::vget;
  s = (lp->*pv)(3);
  printf("%d %d\n", s.a, s.b);
  s = lp->vget(4);
  printf("%d %d\n", s.a, s.b);
  show(lp->tmpl(5));
  auto lam = [&](int v) { return Big{l.k, v, 1}; };
  show(lam(8));
  Big (*conv)(int) = [](int v) { return Big{v, 2, 3}; };
  show(conv(1));
  return 0;
}
#endif
