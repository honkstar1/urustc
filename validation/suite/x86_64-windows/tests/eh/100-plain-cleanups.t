// A function that only destroys locals when an exception passes saves no vector register for its landing pads.
struct S { S(); ~S(); int x; };
struct B { long long a, b, c, d; };
void g(S &);
void f();
void k(B *, B *);
#ifdef CALLEE
void f() { S a; g(a); S b; g(b); }
void k(B *p, B *q) { *p = *q; S a; g(a); }
#else
extern "C" int printf(const char *, ...);
static int live, calls;
S::S() : x(++live) {}
S::~S() { --live; }
void g(S &s) { if (++calls == 2) throw s.x; }
int main() {
    B from{1, 2, 3, 4}, to{};
    try { f(); printf("no throw\n"); } catch (int x) { printf("caught %d, live %d\n", x, live); }
    k(&to, &from);
    printf("%lld %lld %lld %lld, live %d\n", to.a, to.b, to.c, to.d, live);
}
#endif
