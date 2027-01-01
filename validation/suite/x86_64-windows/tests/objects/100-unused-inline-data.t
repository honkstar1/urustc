// Inline data that nothing uses is left out of the object, and so are the
// functions that only it names: some refer to what no object defines. That an
// assembly is in the unit does not keep them.
extern "C" int printf(const char *, ...);
#ifdef CALLEE
int used_by_table(int v) { return v + 1; }
#else
int used_by_table(int v);
int undefined(int v);
inline int bad(int v) { return undefined(v); }
inline int good(int v) { return used_by_table(v); }
template <int N> struct Table {
  using Function = int (*)(int);
  template <int I> static constexpr Function entry = I ? &bad : &good;
  static constexpr Function unused[2] = {&bad, &good};
  static inline Function also_unused = &bad;
};
inline int (*const names_bad)(int) = &bad;
inline const auto *names_names_bad = &names_bad;
struct Dropped { virtual int f() { return undefined(1); } };
inline int makes_dropped() { Dropped d; Dropped *p = &d; return p->f(); }
template <class T> T holder = T(4);
struct Base { virtual int f() { return 1; } };
struct Kept : Base { int f() override { return 7; } };
// Initialized at run time, used or not.
inline int counted = printf("initialized\n");
struct Empty { int v = 3; Empty() { printf("empty\n"); } };
template <class T> struct Holds { static const Empty empty; static int touch() { return empty.v; } };
template <class T> const Empty Holds<T>::empty;
inline const Empty inline_empty;
// Nothing is left of this one's initialization when optimized.
struct Quiet { Quiet(int) {} };
template <class T> struct Calm { static const Quiet quiet; static void touch() { (void)&quiet; } };
template <class T> const Quiet Calm<T>::quiet = Quiet(1);
inline int assembly(int v) { asm("incl %0" : "+r"(v)); return v; }
int main() {
  Base *b = new Kept; Calm<int>::touch();
  printf("%d %d %d %d %d\n", Holds<int>::touch(), assembly(1), Table<0>::entry<0>(1), holder<int>, b->f());
}
#endif
