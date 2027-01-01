// The deleting destructor through a vftable: scalar, array, secondary base, class and sized operator delete, final classes.
extern "C" int printf(const char*, ...);
typedef unsigned long long size_t;
extern "C" void* malloc(size_t);
extern "C" void free(void*);
extern "C" void* __acrt_iob_func(unsigned); extern "C" int setvbuf(void*, char*, int, size_t);
#define HEAP void* operator new(size_t n) { return malloc(n); } void* operator new[](size_t n) { return malloc(n); } \
  void operator delete(void* p) { printf("free\n"); free(p); } void operator delete[](void* p) { printf("free[]\n"); free(p); }
struct A {
  HEAP
  int a = 1;
  virtual void f() { printf("A::f\n"); }
  virtual ~A() { printf("~A %d\n", a); }
};
struct B {
  HEAP
  int b = 2;
  virtual ~B() { printf("~B %d\n", b); }
};
struct Member {
  int m;
  Member() : m(7) {}
  ~Member() { printf("~Member %d\n", m); }
};
struct C : A, B {
  HEAP
  Member member;
  ~C() override { printf("~C\n"); }
};
struct Defaulted : C { Defaulted() { member.m = 8; } ~Defaulted() = default; };
struct Implicit : B { Member member; };
struct Owned : A {
  void* operator new(size_t n) { printf("new %d\n", (int)n); return malloc(n); }
  void operator delete(void* p, size_t n) { printf("delete %d\n", (int)n); free(p); }
  void* operator new[](size_t n) { printf("new[] %d\n", (int)n); return malloc(n); }
  void operator delete[](void* p, size_t n) { printf("delete[] %d\n", (int)n); free(p); }
};
struct Derived : Owned {
  int more[3] = {};
  ~Derived() override { printf("~Derived\n"); }
};
struct Last final : A { ~Last() override { printf("~Last\n"); } };
struct Plain { HEAP Member member; virtual void p() {} ~Plain() { printf("~Plain\n"); } };
extern "C" {
A* make_a(int kind); B* make_b(int kind); Owned* make_owned(int count); A* make_c_array(int count);
void drop_a(A*); void drop_b(B*); void drop_owned_array(Owned*);
}
#ifdef CALLEE
A* make_a(int kind) {
  if (kind == 0) return new A;
  if (kind == 1) return new C;
  if (kind == 2) return new Defaulted;
  if (kind == 3) return new Owned;
  if (kind == 4) return new Derived;
  return new Last;
}
B* make_b(int kind) {
  if (kind == 0) return new B;
  if (kind == 1) return new C;
  return new Implicit;
}
Owned* make_owned(int count) { return count == 0 ? new Owned[0] : count == 2 ? new Owned[2] : new Owned[3]; }
A* make_c_array(int count) { return count == 2 ? new C[2] : new C[1]; }
void drop_a(A* p) { delete p; }
void drop_b(B* p) { delete p; }
void drop_owned_array(Owned* p) { delete[] p; }
#else
int main() {
  setvbuf(__acrt_iob_func(1), 0, 4, 0);
  for (int i = 0; i < 6; ++i) { printf("a%d\n", i); delete make_a(i); printf("a%d there\n", i); drop_a(make_a(i)); }
  for (int i = 0; i < 3; ++i) { printf("b%d\n", i); delete make_b(i); printf("b%d there\n", i); drop_b(make_b(i)); }
  delete[] make_owned(2);
  drop_owned_array(make_owned(3));
  delete[] make_owned(0);
  delete[] static_cast<C*>(make_c_array(2));
  A* null = nullptr;
  delete null;
  delete[] null;
  Last* last = new Last;
  delete last;
  delete new Plain;
  delete new Derived;
  C local;
  return 0;
}
#endif
