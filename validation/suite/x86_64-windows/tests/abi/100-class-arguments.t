// Class arguments: in a register iff the copy constructor is trivial and the size 1/2/4/8; the callee destroys them, left to right.
extern "C" int printf(const char*, ...);
struct Reg {
  int id;
  Reg(int i) : id(i) {}
  ~Reg() { printf("~Reg %d\n", id); }
};
struct Copied {
  int id;
  Copied(int i) : id(i) { printf("Copied %d\n", id); }
  Copied(const Copied& o) : id(o.id + 100) { printf("copy %d\n", id); }
  ~Copied() { printf("~Copied %d\n", id); }
};
struct Large {
  long long a, b, c;
  ~Large() { printf("~Large %lld\n", a); }
};
struct Moved {
  int id;
  Moved(int i) : id(i) {}
  Moved(const Moved&) = default;
  Moved(Moved&& o) : id(o.id + 1000) {}
};
struct Small { short a, b; };
struct Three { char c[3]; };
struct Sink {
  virtual int take(Reg r, Copied c) { return 0; }
};
typedef void (*Forward)(Reg, Copied);
extern "C" {
void two(Reg a, Copied b);
void early(int stop, Reg a, Large b);
void pod(Small s, Three t, Moved m);
void many(int a, int b, int c, int d, Reg e, Copied f);
Sink* sink();
Forward forward();
}
#ifdef CALLEE
// Until vtables are Microsoft's, urc's refer to Itanium type information.
extern "C" { void* _ZTVN10__cxxabiv117__class_type_infoE[4]; void* _ZTVN10__cxxabiv120__si_class_type_infoE[4]; }
void two(Reg a, Copied b) { printf("two %d %d\n", a.id, b.id); }
void early(int stop, Reg a, Large b) {
  if (stop) { printf("early %d\n", a.id); return; }
  printf("late %lld %lld %lld\n", b.a, b.b, b.c);
}
void pod(Small s, Three t, Moved m) { printf("pod %d %d %d %d %d %d\n", s.a, s.b, t.c[0], t.c[1], t.c[2], m.id); }
void many(int a, int b, int c, int d, Reg e, Copied f) { printf("many %d %d %d %d %d %d\n", a, b, c, d, e.id, f.id); }
struct S : Sink {
  int take(Reg r, Copied c) override { return r.id * 10 + c.id; }
};
Sink* sink() { static S s; return &s; }
Forward forward() { return [](Reg a, Copied b) { printf("lambda %d %d\n", a.id, b.id); }; }
#else
struct Local {
  int k;
  Local(Reg r) : k(r.id) {}
  void take(Copied c, Reg r) { printf("member %d %d %d\n", k, c.id, r.id); }
  static void stat(Reg r) { printf("static %d\n", r.id); }
};
template <class... T> void pass(T... t) { two(t...); }
int main() {
  Copied keep(5);
  two(Reg(1), Copied(2));
  printf("-\n");
  two(3, keep);
  printf("-\n");
  early(1, Reg(4), Large{1, 2, 3});
  early(0, Reg(6), Large{7, 8, 9});
  Three t{{1, 2, 3}};
  pod(Small{10, 20}, t, Moved(30));
  many(1, 2, 3, 4, Reg(8), Copied(9));
  printf("-\n");
  int got = sink()->take(Reg(1), Copied(2));
  printf("take %d\n", got);
  forward()(Reg(11), Copied(12));
  printf("-\n");
  Local l(Reg(13));
  l.take(Copied(14), Reg(15));
  Local::stat(Reg(16));
  void (Local::*pm)(Copied, Reg) = &Local::take;
  (l.*pm)(keep, Reg(17));
  auto lam = [](Reg r, Large b) { printf("closure %d %lld\n", r.id, b.a); };
  lam(Reg(18), Large{19, 0, 0});
  Forward conv = [](Reg a, Copied b) { printf("conv %d %d\n", a.id, b.id); };
  conv(Reg(20), Copied(21));
  pass(Reg(22), Copied(23));
  printf("end\n");
  return 0;
}
#endif
