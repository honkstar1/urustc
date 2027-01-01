// The precompiled header of 300-saved-state.t.
#pragma once
extern "C" int printf(char const*, ...);
#define MODE 1
#pragma push_macro("MODE")
#undef MODE
#define MODE 2
enum { first_count = __COUNTER__, second_count = __COUNTER__ };
#pragma pack(push, 1)
struct Packed { char c; int i; };
#pragma pack(push, 2)
extern "C" __declspec(selectany) int forced_symbol = 1;
#pragma comment(linker, "/include:forced_symbol")
#pragma data_seg(push, kept, ".kept")
template<class T, class U = int> struct Pair { static int which() { return 1; } };
template<class T> struct Pair<T*, int> { static int which() { return 2; } };
template<class T> int cached(T) { static int calls = 0; return ++calls; }
inline int (*stored)(int) = [](int x) { return x * 3; };
inline auto closure = [](auto x) { return x + x; };
struct Base { virtual int id() const { return 11; } virtual ~Base() = default; };
struct Left : virtual Base { int l = 1; };
struct Right : virtual Base { int r = 2; };
namespace outer { inline namespace v1 { constexpr int version = 7; } }
namespace alias = outer;
using outer::version;
struct Lazy { int twice(int x) const { return 2 * x; } int (Lazy::*pick() const)(int) const { return &Lazy::twice; } };
constexpr int factorial(int n) { return n < 2 ? 1 : n * factorial(n - 1); }
static_assert(factorial(5) == 120);
__declspec(selectany) int shared_value = 5;
static thread_local int per_thread = 9;
struct Global { int value; Global() : value(cached(1) + 40) {} };
inline Global from_header;
