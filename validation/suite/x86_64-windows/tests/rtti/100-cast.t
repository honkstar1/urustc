// RTTI: typeid of polymorphic objects and dynamic_cast up, down, across and to void* over each other's vftables.
#include "type_info.h"
extern "C" int printf(const char *, ...);
struct A { virtual const char *who() { return "A"; } int a = 1; };
struct C { virtual void g() {} int c = 2; };
struct Plain { int p = 3; };
struct B : A, Plain, C { const char *who() override { return "B"; } int b = 4; };
struct D : B { int d = 5; };
struct Hidden : private A, C { A *base() { return this; } };
struct Twice1 : A {};
struct Twice2 : A {};
struct Both : Twice1, Twice2, C {};
template <class T> struct Holder : T { T *self() { return this; } };
namespace { struct Local : A {}; }
extern "C" A *make(int which);
extern "C" C *make_c(int which);
#ifdef CALLEE
extern "C" A *make(int which) {
  static A a;
  static B b;
  static D d;
  static Hidden h;
  static Both both;
  static Holder<B> held;
  static Local local;
  A *all[] = {&a, &b, &d, h.base(), static_cast<Twice1 *>(&both), &held, &local, static_cast<Twice2 *>(&both)};
  return all[which];
}
extern "C" C *make_c(int which) {
  static C c;
  static D d;
  static Hidden h;
  static Both both;
  C *all[] = {&c, &d, &h, &both};
  return all[which];
}
#else
static long long at(const void *p, const void *base) {
  return p ? static_cast<const char *>(p) - static_cast<const char *>(base) : -999;
}
template <class From> static void casts(From *f) {
  void *whole = dynamic_cast<void *>(f);
  printf("  %s whole=%lld", typeid(*f).name(), at(whole, f));
  printf(" A=%lld B=%lld C=%lld D=%lld", at(dynamic_cast<A *>(f), f), at(dynamic_cast<B *>(f), f),
         at(dynamic_cast<C *>(f), f), at(dynamic_cast<D *>(f), f));
  printf(" T1=%lld T2=%lld", at(dynamic_cast<Twice1 *>(f), f), at(dynamic_cast<Twice2 *>(f), f));
  printf(" H=%lld HB=%lld\n", at(dynamic_cast<Hidden *>(f), f), at(dynamic_cast<Holder<B> *>(f), f));
}
int main() {
  for (int i = 0; i < 8; ++i) {
    A *a = make(i);
    casts(a);
    printf("  %d %d %d\n", typeid(*a) == typeid(A), typeid(*a) == typeid(B), typeid(*a) == typeid(D));
  }
  for (int i = 0; i < 4; ++i) casts(make_c(i));
  A *none = nullptr;
  printf("%d %d\n", dynamic_cast<B *>(none) == nullptr, dynamic_cast<void *>(none) == nullptr);
  B &b = dynamic_cast<B &>(*make(2));
  printf("%s %s\n", b.who(), typeid(b).name());
  B mine;
  A &r = mine;
  printf("%s %d %d\n", typeid(r).name(), dynamic_cast<C &>(r).c, dynamic_cast<B &>(r).b);
  return 0;
}
#endif
