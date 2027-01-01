// Microsoft names: the definition's class key, arrays in function types, unnamed types.
extern "C" int printf(const char *, ...);

class Keyed;
struct Keyed { int v; };
struct Holder { struct { int a; } member; };
typedef decltype(Holder::member) Member;

int keyed(const Keyed *k);
int arrays(int (*f)(int[2], int *const));
int unnamed(const Member &m);

#ifdef CALLEE
int keyed(const Keyed *k) { return k->v; }
int arrays(int (*f)(int[2], int *const)) {
  int a[2] = {3, 4};
  return f(a, a + 1);
}
int unnamed(const Member &m) { return m.a; }
#else
static int sum(int a[2], int *const b) { return a[0] + *b; }
int main() {
  Keyed k = {5};
  Member m = {6};
  printf("%d %d %d\n", keyed(&k), arrays(sum), unnamed(m));
  return 0;
}
#endif
