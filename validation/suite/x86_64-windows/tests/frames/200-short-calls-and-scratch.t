// A function saves its caller's vector registers only where it changes them,
// and a virtual call loads its target in the call, whatever its arguments
// need.
extern "C" int printf(const char *, ...);

#define KEPT __declspec(noinline)

struct Shape {
  Shape *next;
  double size;
  long long tag;
  virtual long long first(Shape *, long long, int, double);
  virtual long long many(Shape *, long long, int, double, int, double, Shape *);
  virtual Shape *self();
};
struct Box : Shape {
  long long first(Shape *s, long long a, int b, double c) override {
    return -Shape::first(s, a, b, c);
  }
  Shape *self() override { return this; }
};

typedef long long (*Hook)(void *, long long, long long, long long, long long);
struct Table { Hook hook; Table *up; };

long long through(Shape *, Shape *);
long long hooked(void *, long long, long long, long long, long long);
long long call_hook(Table *, long long);
unsigned long long wide(float);
double around(double *);

#ifdef CALLEE
KEPT long long Shape::first(Shape *s, long long a, int b, double c) {
  return tag * 1000000 + s->tag * 10000 + a * 100 + b * 10 + (int)c;
}
KEPT long long Shape::many(Shape *s, long long a, int b, double c, int d, double e, Shape *f) {
  return first(s, a, b, c) * 1000 + d * 100 + (int)e * 10 + f->tag;
}
KEPT Shape *Shape::self() { return next; }


KEPT long long through(Shape *a, Shape *b) {
  long long sum = b->next->first(a, a->tag, 3, b->size);
  sum += a->self()->first(b, b->next->tag, 4, a->size);
  sum += a->next->many(b->self(), b->tag, 5, a->size, 6, b->size, a);
  return sum;
}

KEPT long long hooked(void *t, long long a, long long b, long long c, long long d) {
  return ((Table *)t)->up ? a * 1000 + b * 100 + c * 10 + d : -a;
}
KEPT long long call_hook(Table *t, long long a) {
  long long r = t->up->hook(t, a, a + 1, a + 2, a + 3);
  return r + t->hook(t->up, r, 0, 0, a);
}

// Conversions and differences that take a register besides their own.
KEPT unsigned long long wide(float x) { return (unsigned long long)x; }
KEPT double less(double a, double b) { return b - a; }
KEPT double mixed(double a, double b, double c, double d, double *to) {
  double x = a - b, y = b - c, z = c - d, w = d - a;
  for (int i = 0; i < 4; i++) {
    double t = x / y;
    x = y - z * t;
    y = less(t, w);
    z = (double)wide((float)(z * z)) - t;
    w = a / (b + w * w);
    to[i] = x + y + z + w;
  }
  return x - y - z - w;
}
// Ten values that stay in registers while others run.
KEPT double around(double *v) {
  double a = v[0], b = v[1], c = v[2], d = v[3], e = v[4];
  double f = v[5], g = v[6], h = v[7], i = v[8], j = v[9], to[4], sum = 0;
  for (int k = 0; k < 3; k++) {
    a += b * c; b -= c * d; c += d * e; d -= e * f; e += f * g;
    f -= g * h; g += h * i; h -= i * j; i += j * a; j -= a * b;
    a /= 64; b /= 64; c /= 64; d /= 64; e /= 64; f /= 64; g /= 64; h /= 64; i /= 64; j /= 64;
  }
  sum = mixed(a, b, c, d, to);
  return sum + a + b + c + d + e + f + g + h + i + j + to[0] + to[3];
}
#else
int main() {
  Shape s;
  Box b;
  s.next = &b; s.size = 2.5; s.tag = 7;
  b.next = &s; b.size = 8.25; b.tag = 9;
  printf("%lld %lld\n", through(&s, &b), through(&b, &s));
  Table up = {hooked, nullptr}, t = {hooked, &up};
  printf("%lld\n", call_hook(&t, 5));
  printf("%llu %llu\n", wide(3.0f), wide(1.0e19f));
  double v[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
  double first = around(v), second = around(v);
  printf("%.6f %d\n", first, first == second);
}
#endif
