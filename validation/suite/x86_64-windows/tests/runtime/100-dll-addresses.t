// addresses of dllimport functions and variables are the exporting image's, also in static data
extern "C" int printf(const char *, ...);
#ifdef CALLEE
#define API __declspec(dllexport)
#else
#define API __declspec(dllimport)
#endif
API void f();
API void g();
API extern int v;
struct API C { static void s(); static int d; };
API bool same(void (*a)(), void (*b)(), int* p);
#ifdef CALLEE
void f() {}
void g() {}
int v = 4;
void C::s() {}
int C::d = 6;
bool same(void (*a)(), void (*b)(), int* p) { return a == f && b == C::s && p == &v; }
#else
struct S { int n; void (*h)(); int* q; };
void (*pf)() = f;
void (*functions[])() = {g, C::s};
int* variables[] = {&v, &C::d};
S s = {1, f, &v};
void (&r)() = f;
template<void (*F)()> struct T { void (*get())() { return F; } };
const S cs = {2, f, &C::d};
S local() { static S l = {3, f, &v}; return l; }
int main() {
    T<f> t;
    printf("%d\n", same(pf, functions[1], &v));
    printf("%d %d %d\n", same(f, C::s, variables[0]), same(s.h, C::s, s.q), same(r, C::s, &v));
    printf("%d %d %d\n", same(t.get(), C::s, &v), same(cs.h, C::s, &v), same(local().h, C::s, local().q));
    printf("%d %d %d\n", functions[0] == g, *variables[1], *cs.q);
    return 0;
}
#endif
