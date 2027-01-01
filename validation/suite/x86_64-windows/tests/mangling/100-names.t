// C++ names of functions and variables agree with clang: overloads, scopes, templates, arrays, statics.
extern "C" int printf(const char*, ...);
namespace N {
struct S { static int twice(int v); int get(int a, int b) const; };
template <class T> struct W { T value; };
}
struct Pair { int a, b; };
int pick(int);
int pick(const int*);
int sum(int (&)[3]);
int head(int[], int* const);
int unwrap(N::W<int>, N::W<int>*, Pair, Pair);
long long wide(const long long, long long);
template <class T> T ident(T v);
extern int counter;
extern const char* label;
#ifdef CALLEE
int N::S::twice(int v) { return 2 * v; }
int N::S::get(int a, int b) const { return a - b; }
int pick(int v) { return v + 1; }
int pick(const int* p) { return *p + 2; }
int sum(int (&a)[3]) { return a[0] + a[1] + a[2]; }
int head(int a[], int* const b) { return a[0] * 10 + *b; }
int unwrap(N::W<int> a, N::W<int>* b, Pair c, Pair d) { return a.value + b->value * 10 + c.a * 100 + d.b * 1000; }
long long wide(const long long a, long long b) { return a * 1000 + b; }
template <> int ident<int>(int v) { return v + 7; }
int counter = 41;
const char* label = "names";
#else
template <> int ident<int>(int v);
int main() {
    int values[3] = {1, 2, 3};
    N::W<int> w{4};
    N::S s;
    printf("%d %d %d %d\n", N::S::twice(5), s.get(9, 2), pick(1), pick(values));
    printf("%d %d %d\n", sum(values), head(values, values + 2), unwrap(w, &w, Pair{5, 6}, Pair{7, 8}));
    printf("%lld %d %d %s\n", wide(3, 4), ident<int>(1), counter, label);
    return 0;
}
#endif
