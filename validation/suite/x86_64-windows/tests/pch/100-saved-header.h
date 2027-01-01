// The precompiled header of 100-saved-header.t.
extern "C" int printf(char const*, ...);
#define SQUARE(x) ((x) * (x))
#define REDEFINED 1
static int counter = 40;
inline int next() { static int calls = 0; return ++calls + counter; }
template<class T, int N> struct Array {
  T items[N];
  T sum() const { T total = T(); for (int i = 0; i < N; ++i) total += items[i]; return total; }
};
template<class T> T twice(T x) { return x + x; }
template<class T> concept Small = sizeof(T) <= 4;
struct Shape { virtual ~Shape() {} virtual int area() const = 0; };
struct Square : Shape { int side; explicit Square(int s) : side(s) {} int area() const override { return SQUARE(side); } };
constexpr int table[] = {3, 1, 4, 1, 5};
extern template int twice<int>(int);
template<class T> struct Typed { using Type = T; };
struct Provider { template<class T> struct Cell { T item; }; enum Kind { Plain = 3, Other }; };
template<class Base> struct Mixin : Base {};
struct Derived : Typed<long long>, Mixin<Provider> { int count(int x); };
enum class Color { Red = 6, Green };
int from_callee(Shape const& shape);
namespace { int hidden(int x) { return x ^ 1; } }
