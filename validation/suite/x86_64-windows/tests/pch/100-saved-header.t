// Goes on from a saved header: its macros (one undefined and defined anew),
// templates instantiated before and after it, internal names, statics of inline
// functions, a class with its vftable, constants, names from the bases
// of a class that its template parameter names, enumerations, and namespaces opened again.
#undef REDEFINED
#define REDEFINED 2
namespace { int hidden(long x) { return int(x) + 100; } }
#ifdef CALLEE
template int twice<int>(int);
int from_callee(Shape const& shape) { return shape.area() + hidden(4) + next(); }
#else
template<> struct Array<char, 2> { int sum() const { return -2; } };
auto pick = []<Small T>(T x) { return twice(x); };
Derived::Type wide(Derived::Type x) { return x * Derived::Other; }
int Derived::count(int x) { Cell<int> cell = {x}; return cell.item * sizeof(Cell<Type>); }
int color() { using enum Color; return int(Green); }
int main() {
  Square square(5);
  Array<int, 3> array = {1, 2, 3};
  printf("%d %d\n", REDEFINED, from_callee(square));
  printf("%d %d %d\n", array.sum(), Array<char, 2>().sum(), Array<long long, 1>{{7}}.sum() == 7);
  printf("%d %d %d\n", pick(21), hidden(4), hidden(4L));
  printf("%d %lld\n", int(sizeof(wide(1))), wide(10));
  printf("%d %d\n", Derived().count(3), color());
  printf("%d %d\n", next(), table[4]);
}
#endif
