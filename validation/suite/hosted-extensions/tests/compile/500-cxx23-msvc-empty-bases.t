// __declspec(empty_bases) lets empty base classes take no room on the msvc target.
struct A {};
struct B {};
struct C {};

struct Spread : A, B, C { int x; };
static_assert(sizeof(Spread) == 8 && __builtin_offsetof(Spread, x) == 4, "without the attribute");

struct __declspec(empty_bases) Folded : A, B, C { int x; };
static_assert(sizeof(Folded) == 4 && __builtin_offsetof(Folded, x) == 0, "with it");

struct __declspec(empty_bases) Nothing : A, B {};
static_assert(sizeof(Nothing) == 1, "an empty class of empty bases");

struct After : Nothing { char c; };
static_assert(sizeof(After) == 1, "which is a zero-sized base itself");

template<class... T> struct __declspec(empty_bases) Mix : T... { short s; };
static_assert(sizeof(Mix<A, B, C>) == 2, "a specialization keeps the attribute");

int main() { return 0; }
