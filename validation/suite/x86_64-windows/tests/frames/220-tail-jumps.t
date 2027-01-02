// A function whose last act is a call jumps to the other function, unless its
// frame is still needed: for an argument, for an object with a destructor, for
// arguments in memory, or because it may not let an exception out.
extern "C" int printf(const char *, ...);
extern "C" unsigned short RtlCaptureStackBackTrace(unsigned long, unsigned long, void **,
                                                   unsigned long *);
extern "C" void exit(int);
typedef void (*Handler)();
extern "C" Handler set_terminate(Handler) noexcept;

#define KEPT __declspec(noinline)
typedef long long word;

struct Shape {
  word tag;
  virtual word get(word a, double b);
  virtual word pass(word a, double b);
  virtual word many(word a, word b, word c, word d, word e);
};
struct Guard { word *at; KEPT ~Guard() { *at += 1; } };
struct Triple { word a, b, c; };

word forward(Shape *s, word a);
word direct(word a, word b);
word through(word (*const *hooks)(word, word), word a);
word saved(word a, word b, word (*hook)(word, word));
word local(word a);
word guarded(word a, word *count);
word stacked(Shape *s, word a);
Triple triple(word a);
double real(double a, double b);
word choose(int which, word a, word b);
word vectors(const double *v, word (*hook)(word, word));
word thrown(word a);
word sealed(word a) noexcept;
int depth();
int depth_by_jump();
word sum(word a, word b);

#ifdef CALLEE
KEPT word Shape::get(word a, double b) { return tag * 1000 + a * 10 + (word)b; }
KEPT word Shape::pass(word a, double b) { return get(a + 1, b * 2); }
KEPT word Shape::many(word a, word b, word c, word d, word e) {
  return tag + a * 2 + b * 3 + c * 5 + d * 7 + e * 11;
}
KEPT word sum(word a, word b) { return a * 100 + b; }
KEPT word forward(Shape *s, word a) { return s->pass(a * 2, 3.5); }
KEPT word direct(word a, word b) { return sum(b, a); }
KEPT word through(word (*const *hooks)(word, word), word a) { return hooks[1](a, a + 1); }
KEPT word saved(word a, word b, word (*hook)(word, word)) {
  word x = hook(a, b), y = hook(b, x), z = hook(x, y);
  return hook(x + y, z + a + b);
}
KEPT word read(const word *at, int n) {
  word r = 0;
  for (int i = 0; i < n; i++) r = r * 10 + at[i];
  return r;
}
KEPT word local(word a) {
  word v[3] = {a, a + 1, a + 2};
  return read(v, 3);
}
KEPT word guarded(word a, word *count) {
  Guard g = {count};
  return sum(a, *count);
}
KEPT word stacked(Shape *s, word a) { return s->many(a, a + 1, a + 2, a + 3, a + 4); }
KEPT Triple build(word a, word b) { return {a, b, a + b}; }
KEPT Triple triple(word a) { return build(a, a * 2); }
KEPT double scale(double a, double b) { return a * 4 + b; }
KEPT double real(double a, double b) { return scale(b, a); }
KEPT word choose(int which, word a, word b) {
  switch (which) {
  case 0: return sum(a, b);
  case 1: return sum(b, a) + 1;
  case 2: return direct(a, b);
  default: return local(b);
  }
}
KEPT word vectors(const double *v, word (*hook)(word, word)) {
  double a = v[0], b = v[1], c = v[2], d = v[3], e = v[4], f = v[5], g = v[6];
  for (int i = 0; i < 3; i++) {
    a += (double)hook((word)b, (word)c);
    b += a * d; c += e * f; d += g;
  }
  return hook((word)(a + b), (word)(c + d + e + f + g));
}
KEPT word raise(word a) {
  if (a > 5) throw a;
  return a;
}
KEPT word thrown(word a) { return raise(a + 1); }
KEPT word sealed(word a) noexcept { return raise(a + 1); }
KEPT int depth() {
  void *at[64];
  return RtlCaptureStackBackTrace(0, 64, at, nullptr);
}
KEPT int depth_by_jump() { return depth(); }
#else
static void ended() {
  printf("terminated\n");
  exit(0);
}
int main() {
  Shape s;
  s.tag = 7;
  word (*const hooks[])(word, word) = {direct, sum};
  word count = 3;
  printf("%lld %lld %lld\n", forward(&s, 4), direct(5, 6), through(hooks, 8));
  printf("%lld %lld\n", saved(1, 2, hooks[0]), local(3));
  printf("%lld", guarded(4, &count));
  printf(" %lld %lld\n", count, stacked(&s, 1));
  Triple t = triple(21);
  printf("%lld %lld %lld %g\n", t.a, t.b, t.c, real(1.5, 2.25));
  for (int i = 0; i < 4; i++) printf("%lld ", choose(i, 12, 34));
  double v[] = {1, 2, 3, 4, 5, 6, 7};
  printf("%lld\n", vectors(v, sum));
  try {
    printf("%lld ", thrown(2));
    printf("%lld\n", thrown(9));
  } catch (word w) {
    printf("caught %lld\n", w);
  }
  int levels = depth_by_jump() - depth();
  printf("%d\n", levels == 0 || levels == 1);
  set_terminate(ended);
  printf("%lld\n", sealed(1));
  try {
    printf("%lld\n", sealed(8));
  } catch (word w) {
    printf("escaped %lld\n", w);
  }
}
#endif
