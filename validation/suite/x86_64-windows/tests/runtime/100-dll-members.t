// the implicit and defaulted members of dllexport classes are the exporting half's
extern "C" int printf(const char *, ...);
#ifdef CALLEE
#define API __declspec(dllexport)
#else
#define API __declspec(dllimport)
#endif

struct M {
    int v;
    M() : v(1) {}
    M(const M& o) : v(o.v + 10) {}
    M(M&& o) : v(o.v + 100) {}
    M& operator=(const M& o) { v = o.v + 1000; return *this; }
    M& operator=(M&& o) { v = o.v + 2000; return *this; }
    ~M() { printf("~M %d\n", v); }
};
struct API Plain { M m; };
struct API Trivial { int x; };
struct API Initialized { int x = 5; };
struct API Poly { virtual int f() { return 3; } M m; };
struct API Defaulted {
    Defaulted() = default;
    Defaulted(const Defaulted&) = default;
    virtual ~Defaulted() = default;
    int x = 7;
};
// Members that cannot be defined are deleted, not errors.
struct NoDefault { NoDefault(int a) : v(a) {} int v; };
struct API Restricted { NoDefault n; };
struct API Referring { int& r; const int c; };
template<class T> struct Overlay { M m; T t{}; Overlay() {} T get() const { return t; } };
template struct API Overlay<int>;
template<class T> struct Base { M m; T t{}; T twice() const { return t + t; } };
struct API Derived : Base<int> {};
template<class T> struct API Implicit { M m; T t{}; };
#ifdef CALLEE
API void use(Implicit<char>&) {}
void touch() { Implicit<char> i; use(i); }
#else
API void use(Implicit<char>&);
#endif

#ifndef CALLEE
typedef Trivial& (Trivial::*Assign)(const Trivial&);
template<class T> void run(const char* name) {
    T a, b(a);
    a = b;
    T c(static_cast<T&&>(a));
    c = static_cast<T&&>(b);
    printf("%s %d %d %d\n", name, a.m.v, b.m.v, c.m.v);
}
int main() {
    run<Plain>("plain");
    run<Poly>("poly");
    run<Overlay<int>>("overlay");
    run<Derived>("derived");
    run<Implicit<char>>("implicit");
    Assign assign = &Trivial::operator=;
    Trivial x = {1}, y = {2};
    (x.*assign)(y);
    Initialized i;
    Defaulted d, e(d);
    Derived g;
    Restricted r = {NoDefault(4)}, s(r);
    printf("%d %d %d %d %d\n", x.x, i.x, e.x, g.twice(), s.n.v);
    Implicit<char> u;
    use(u);
    return 0;
}
#endif
