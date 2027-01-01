// RTTI of classes with virtual bases: typeid and dynamic_cast down, across, up and to void* over each other's tables.
#include "type_info.h"
extern "C" int printf(const char *, ...);
struct V { virtual const char *who() { return "V"; } int v = 1; };
struct L : virtual V { virtual void l() {} int x = 2; };
struct R : virtual V { virtual void r() {} int y = 3; };
struct Join : L, R { const char *who() override { return "Join"; } int j = 4; };
struct More : Join { int m = 5; };
// No vfptr of their own: the runtime reads the virtual base's.
struct P { virtual void p() {} int a = 6; };
struct Q : virtual P { int q = 7; };
struct S : virtual P { int s = 8; };
struct QS : Q, S { int t = 9; };
// A constructor and an override give the virtual base a vtordisp.
struct Disp : virtual V { Disp() {} const char *who() override { return "Disp"; } virtual void own() {} int d = 10; };
struct Below : Disp { int e = 11; };
// Private and repeated bases.
struct Hidden : private virtual V, L { V *base() { return this; } };
struct N1 : V {};
struct Twice : N1, L { int w = 12; };
namespace { struct Local : virtual V {}; }
extern "C" V *make(int which);
extern "C" P *make_p(int which);
#ifdef CALLEE
extern "C" V *make(int which) {
  static V v;
  static L l;
  static Join join;
  static More more;
  static Disp disp;
  static Below below;
  static Hidden hidden;
  static Twice twice;
  static Local local;
  V *all[] = {&v, &l, &join, &more, &disp, &below, hidden.base(), static_cast<L *>(&twice), &local,
              static_cast<N1 *>(&twice)};
  return all[which];
}
extern "C" P *make_p(int which) {
  static P p;
  static Q q;
  static S s;
  static QS qs;
  P *all[] = {&p, &q, &s, &qs, nullptr};
  return all[which];
}
#else
static long long at(const void *p, const void *base) {
  return p ? static_cast<const char *>(p) - static_cast<const char *>(base) : -999;
}
template <class From> static void casts(From *f) {
  void *whole = dynamic_cast<void *>(f);
  printf("  %s whole=%lld", typeid(*f).name(), at(whole, f));
  printf(" V=%lld L=%lld R=%lld J=%lld M=%lld", at(dynamic_cast<V *>(f), f), at(dynamic_cast<L *>(f), f),
         at(dynamic_cast<R *>(f), f), at(dynamic_cast<Join *>(f), f), at(dynamic_cast<More *>(f), f));
  printf(" D=%lld B=%lld H=%lld T=%lld N=%lld\n", at(dynamic_cast<Disp *>(f), f), at(dynamic_cast<Below *>(f), f),
         at(dynamic_cast<Hidden *>(f), f), at(dynamic_cast<Twice *>(f), f), at(dynamic_cast<N1 *>(f), f));
}
template <class From> static void casts_p(From *f) {
  printf("  whole=%lld P=%lld Q=%lld S=%lld QS=%lld", at(dynamic_cast<void *>(f), f), at(dynamic_cast<P *>(f), f),
         at(dynamic_cast<Q *>(f), f), at(dynamic_cast<S *>(f), f), at(dynamic_cast<QS *>(f), f));
  if (f) printf(" %s", typeid(*f).name());
  printf("\n");
}
int main() {
  for (int i = 0; i < 10; ++i) {
    V *v = make(i);
    casts(v);
    L *l = dynamic_cast<L *>(v);
    R *r = dynamic_cast<R *>(v);
    if (l) { printf(" from L"); casts(l); }
    if (r) { printf(" from R"); casts(r); }
    printf("  %s %d %d\n", v->who(), typeid(*v) == typeid(Join), typeid(*v) == typeid(Disp));
  }
  for (int i = 0; i < 5; ++i) {
    P *p = make_p(i);
    casts_p(p);
    Q *q = dynamic_cast<Q *>(p);
    S *s = dynamic_cast<S *>(p);
    printf(" from Q"); casts_p(q);
    printf(" from S"); casts_p(s);
  }
  Q &q = dynamic_cast<Q &>(*make_p(3));
  printf("%s %d %lld\n", typeid(q).name(), dynamic_cast<S &>(q).s, at(&dynamic_cast<P &>(q), &q));
  More mine;
  L &r = mine;
  printf("%s %d %d\n", typeid(r).name(), dynamic_cast<R &>(r).y, dynamic_cast<More &>(r).m);
  return 0;
}
#endif
