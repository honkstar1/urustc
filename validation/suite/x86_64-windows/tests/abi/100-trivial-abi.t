// clang's trivial_abi: a class with a copy constructor and a destructor of its
// own still goes in a register, and so does a class that only holds one.
extern "C" int printf(const char*, ...);
#if !__has_cpp_attribute(clang::trivial_abi) || !__has_attribute(trivial_abi)
#error
#endif
extern int live;
extern int value;
template <class T> struct [[clang::trivial_abi]] Ref {
  T* p;
  Ref(T* q) : p(q) { ++live; }
  Ref(const Ref& r) : p(r.p) { ++live; }
  Ref(Ref&& r) noexcept : p(r.p) { r.p = nullptr; ++live; }
  ~Ref() { --live; }
};
struct Gnu { int* p; Gnu(int* q) : p(q) { ++live; } Gnu(const Gnu& r) : p(r.p) { ++live; } ~Gnu() { --live; } } __attribute__((trivial_abi));
struct Plain { int* p; Plain(int* q) : p(q) { ++live; } Plain(const Plain& r) : p(r.p) { ++live; } ~Plain() { --live; } };
struct Holder { Ref<int> r; };
struct Derived : Ref<int> { using Ref<int>::Ref; };
struct Array { Ref<int> r[1]; };
struct Written { Ref<int> r; Written(int* q) : r(q) {} ~Written() {} };
struct [[clang::trivial_abi]] MoveOnly { int* p; MoveOnly(int* q) : p(q) {} MoveOnly(MoveOnly&& r) : p(r.p) {} ~MoveOnly() {} };
struct [[clang::trivial_abi]] HoldsPlain { Plain r; HoldsPlain(int* q) : r(q) {} HoldsPlain(const HoldsPlain& o) : r(o.r) {} ~HoldsPlain() {} };
struct [[clang::trivial_abi]] Virtual { virtual void f() {} Virtual(int*) {} Virtual(const Virtual&) {} ~Virtual() {} };
struct [[clang::trivial_abi]] Large { int* p; int* q; Large(int* r) : p(r), q(r) { ++live; } Large(const Large& r) : p(r.p), q(r.q) { ++live; } ~Large() { --live; } };

struct Object {
  Ref<int> held;
  Object() : held(nullptr) {}
  int get(Ref<int> r);
};
bool seen(const int* p);
int use(Ref<int> r, int k, Ref<int> s);
int both(Large l, Gnu g);
#ifdef CALLEE
// The callee sees the register as it is.
bool seen(const int* p) { return p == &value; }
int use(Ref<int> r, int k, Ref<int> s) { return *r.p + k + *s.p; }
int both(Large l, Gnu g) { return *l.p + *l.q + *g.p; }
int Object::get(Ref<int> r) { held.p = r.p; return *held.p; }
#else
int live;
int value = 42;
template <class C> __declspec(noinline) bool in_register(C c) {
  bool (*volatile f)(const int*) = seen;
  return ((bool (*)(C))f)(static_cast<C&&>(c));
}

int main() {
  int* v = &value;
  printf("ref %d gnu %d plain %d holder %d derived %d array %d\n", in_register(Ref<int>(v)), in_register(Gnu(v)),
         in_register(Plain(v)), in_register(Holder{v}), in_register(Derived(v)), in_register(Array{{v}}));
  printf("written %d move-only %d holds-plain %d virtual %d large %d\n", in_register(Written(v)), in_register(MoveOnly(v)),
         in_register(HoldsPlain(v)), in_register(Virtual(v)), in_register(Large(v)));
  live = 0;
  {
    Ref<int> a(v);
    Object o;
    int (Object::*volatile m)(Ref<int>) = &Object::get;
    printf("%d %d %d %d\n", use(a, 1, v), (o.*m)(a), both(v, v), live);
  }
  printf("live %d\n", live);
}
#endif
