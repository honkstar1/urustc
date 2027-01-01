// A declaration with linkage inside a function names the entity of the namespace.
extern "C" int printf(const char*, ...);
namespace outer {
#ifdef CALLEE
double shared = 1.5;
int helper(int x) { return x + 1; }
namespace inner { int deep = 7; }
#else
double use() { extern double shared; int helper(int); return shared + helper(2); }
template <class T> inline const char* const* table() {
    static constexpr const char* names[] = {sizeof(T) == 1 ? "one" : "other"};
    return names;
}
inline const char* const* table() {
    static constexpr const char* names[] = {"plain"};
    return names;
}
struct S { double member(); static int counted() { static int n = 0; return ++n; } };
double S::member() { extern double shared; { extern double shared; shared += 1; } return shared; }
namespace inner { int read() { extern int deep; return deep; } }
#endif
}
#ifdef CALLEE
int global_one = 11;
#else
int main() {
    extern int global_one;
    double a = outer::use(), b = outer::S().member();
    outer::S::counted();
    printf("%s %s %s\n", outer::table<char>()[0], outer::table<int>()[0], outer::table()[0]);
    auto lambda = [] { extern int global_one; return global_one; };
    printf("%d %d\n", outer::S::counted(), lambda());
}
#endif
