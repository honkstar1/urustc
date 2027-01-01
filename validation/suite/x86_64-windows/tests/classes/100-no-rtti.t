// Polymorphic classes need no run-time type information: no object refers to any.
// Each half keeps its objects to itself, as the vtable layouts differ.
extern "C" int printf(const char *, ...);
extern "C" int callee_run(int x);

struct A { virtual int f(int x) { return x + 1; } };
struct B : A { int f(int x) override { return x + 2; } };
struct C { virtual int g() { return 40; } };
struct D : B, C { int f(int x) override { return x + 3; } int g() override { return 50; } };

#ifdef CALLEE
extern "C" int callee_run(int x) {
    D d;
    A *a = &d;
    C *c = &d;
    return a->f(x) * 1000 + c->g();
}
#else
int main() {
    B b;
    A *a = &b;
    printf("%d %d\n", a->f(5), callee_run(7));
    return 0;
}
#endif
