#define HEADER_LIMIT 40
namespace N {
struct Outer {
  struct Inner;
  Inner* make(int Inner) const;
  int value;
};
// Parameters and block names that the unit declares anew as types.
inline int locals(int T, int U) {
  int V = T + U;
  { typedef int Local; struct Block { Local a; }; Block b = {V}; V = b.a; }
  for (int W = 0; W != 2; ++W) V += W;
  return V;
}
}
template<class T> struct Box {
  T item;
  T get(T fallback) const;
  template<class U> U as() const { return U(item); }
};
auto twice_of = [](int n) { return n * 2; };
template<class V> struct Check {
  static_assert(sizeof(V) == 1, "V must be one byte");
};
