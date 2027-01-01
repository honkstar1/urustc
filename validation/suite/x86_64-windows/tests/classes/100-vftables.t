// Vftables across compilers: overload groups, secondary bases, covariant results, pure slots, construction order.
extern "C" int printf(const char*, ...);
extern "C" void* malloc(unsigned long long);
extern "C" void free(void*);
#define HEAP void* operator new(unsigned long long n) { return malloc(n); } \
  void operator delete(void* p) { free(p); } void operator delete[](void* p) { free(p); }
struct A {
  HEAP
  int a = 1;
  virtual void f() { printf("A::f %d\n", a); }
  virtual void g(int) { printf("A::g(int) %d\n", a); }
  virtual void g(double) { printf("A::g(double) %d\n", a); }
  virtual void h() { printf("A::h %d\n", a); }
  virtual void g(char) { printf("A::g(char) %d\n", a); }
};
struct B {
  int b = 2;
  virtual void k() { printf("B::k %d\n", b); }
  virtual void m() { printf("B::m %d\n", b); }
  virtual B* self() { printf("B::self %d\n", b); return this; }
};
struct C : A, B {
  HEAP
  int c = 3;
  void h() override { printf("C::h %d %d %d\n", a, b, c); }
  void m() override { printf("C::m %d %d %d\n", a, b, c); }
  C* self() override { printf("C::self %d\n", c); return this; }
  virtual void n(int) { printf("C::n(int) %d\n", c); }
  virtual void z() { printf("C::z %d\n", c); }
  virtual void n(double) { printf("C::n(double) %d\n", c); }
};
struct D : C {
  int d = 4;
  void k() override { printf("D::k %d %d %d\n", b, c, d); }
  void m() override { printf("D::m %d %d\n", b, d); C::m(); }
  D* self() override { printf("D::self %d\n", d); return this; }
  void g(double) override { printf("D::g(double) %d\n", d); }
};
struct I { virtual void run(int) = 0; virtual int value() = 0; };
struct Base {
  HEAP
  Base() { show("Base()"); }
  virtual const char* name() { return "Base"; }
  void show(const char* at) { printf("%s sees %s\n", at, name()); }
  virtual ~Base() { show("~Base"); }
};
struct Other {
  Other() { where(); }
  virtual void where() { printf("Other::where\n"); }
};
struct Leaf : Other, Base {
  HEAP
  Leaf() { show("Leaf()"); where(); }
  const char* name() override { return "Leaf"; }
  void where() override { printf("Leaf::where %s\n", name()); }
  ~Leaf() override { show("~Leaf"); }
};
extern "C" {
C* make_c(); D* make_d(); I* make_i(int seed); void use_leaf(); C* global_c(); D* global_d();
}
#ifdef CALLEE
struct Impl : I {
  int total;
  HEAP
  Impl(int s) : total(s) {}
  void run(int v) override { total += v; }
  int value() override { return total; }
};
C first_c;
D first_d;
C* global_c() { return &first_c; }
D* global_d() { return &first_d; }
C* make_c() { return new C; }
D* make_d() { return new D; }
I* make_i(int seed) { return new Impl(seed); }
void use_leaf() { Leaf leaf; Base* base = &leaf; base->show("use"); }
#else
extern "C" void* __acrt_iob_func(unsigned); extern "C" int setvbuf(void*, char*, int, unsigned long long);
static void through_a(A* a) { a->f(); a->g(1); a->g(1.5); a->g('x'); a->h(); }
static void through_b(B* b) { b->k(); b->m(); B* s = b->self(); s->k(); }
struct Local : D {
  void k() override { printf("Local::k %d\n", d); }
  void z() override { printf("Local::z %d\n", c); }
};
int main() {
  setvbuf(__acrt_iob_func(1), 0, 4, 0);
  C* c = make_c();
  through_a(c); through_b(c);
  c->m(); c->n(1); c->n(2.0); c->z(); c->self()->z();
  D* d = make_d();
  through_a(d); through_b(d);
  d->m(); d->k(); d->self()->n(3); static_cast<C*>(d)->self()->z();
  A* a = d; C* back = static_cast<C*>(a); B* b = back; static_cast<D*>(b)->k();
  Local local; through_a(&local); through_b(&local); local.z(); static_cast<C&>(local).z();
  I* i = make_i(40); i->run(2); printf("I %d\n", i->value());
  through_a(global_c()); through_b(global_c()); through_a(global_d()); through_b(global_d());
  use_leaf();
  Leaf leaf;
  return 0;
}
#endif
