// Pointers to member functions of classes with virtual inheritance: constants, conversions, calls and comparisons.
extern "C" int printf(const char *, ...);
struct V { int v = 1; virtual int f() { return v * 100; } int g() { return v; } };
struct N { int n = 2; int nf() { return n * 10; } };
struct D : N, virtual V { int d = 3; int h() { return d * 10 + n; } virtual int own() { return d + 7; } };
// A base with a vbptr behind the primary one: offsets count from it.
struct Vb : virtual V { int vb = 4; int vbf() { return vb * 10; } };
struct B1 { int b1 = 5; virtual void bf() {} };
struct H : B1, Vb { int h = 6; int hf() { return h * 10 + b1; } };
struct M1 { int m1 = 8; int m1f() { return m1; } };
struct G : M1, N, Vb { int g = 9; int gf() { return g; } };
// Overrides of a virtual base's function, with the base's slot renumbered below.
struct Over : virtual V { int o = 11; int f() override { return o + 1000; } };
struct W { int w = 12; virtual void wf() {} };
struct Wider : virtual W, Over { int z = 13; };
// Used as a member pointer before it is defined.
struct U;
typedef int (U::*UFunction)();
struct U : N, virtual V { int u = 14; int uf() { return u + n; } };

struct Set {
  int (D::*call[4])();
  int (H::*hcall[2])();
  int (G::*gcall[4])();
};
extern "C" void fill(Set *set);
extern "C" int (D::*pick(int which))();
extern "C" int (Over::*pick_over())();
extern "C" void pick_unknown(UFunction *call);
#ifdef CALLEE
extern "C" void fill(Set *set) {
  *set = {{&D::h, &D::nf, &D::own, nullptr}, {&H::hf, &Vb::vbf}, {&G::gf, &Vb::vbf, &M1::m1f, &N::nf}};
}
extern "C" int (D::*pick(int which))() {
  int (D::*all[])() = {&D::h, &D::nf, &D::own, nullptr};
  return all[which];
}
extern "C" int (Over::*pick_over())() { return &Over::f; }
extern "C" void pick_unknown(UFunction *call) { *call = &U::uf; }
#else
int (D::*call_h)() = &D::h;
int (D::*call_n)() = &N::nf;
int (D::*call_own)() = &D::own;
int (D::*call_null)() = nullptr;
int (H::*call_vb)() = &Vb::vbf;
template <class C> static void call(C &c, int (C::*p)()) {
  if (p) printf(" %d", (c.*p)());
  else printf(" -");
}
static int (H::*to_h(int (Vb::*p)()))() { return p; }
static int (G::*to_g(int (N::*p)()))() { return p; }
int main() {
  Set s;
  fill(&s);
  D d; H h; G g;
  for (auto p : s.call) call(d, p);
  for (auto p : s.hcall) call(h, p);
  for (auto p : s.gcall) call(g, p);
  printf("\n");
  call(d, call_h); call(d, call_n); call(d, call_own); call(d, call_null); call(h, call_vb);
  printf("\n");
  for (int k = 0; k < 4; ++k) {
    int (D::*p)() = pick(k);
    call(d, p);
    printf(" %d%d%d%d", !p, p == s.call[k], p != call_h, p == nullptr);
  }
  printf("\n");
  int (Vb::*no_call)() = nullptr;
  call(h, to_h(&Vb::vbf)); call(h, to_h(no_call)); call(g, to_g(&N::nf));
  printf(" %d\n", to_h(&Vb::vbf) == call_vb);
  // Through a virtual base's table.
  Over o; Wider wider;
  int (Over::*over)() = pick_over();
  int (Wider::*wide)() = over;
  call(o, over); call<Wider>(wider, over); call(wider, wide);
  int (Over::*over_here)() = &Over::f;
  printf(" %d\n", over == over_here);
  UFunction uc;
  pick_unknown(&uc);
  U u;
  call(u, uc);
  printf(" %d\n", uc == &U::uf);
  return 0;
}
#endif
