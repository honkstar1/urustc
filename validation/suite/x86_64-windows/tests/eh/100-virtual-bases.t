// unwinding of constructors and destructors of classes with virtual bases, complete object and base subobject
extern "C" int printf(const char *, ...);
extern "C" int fail_at;
extern "C" void step(const char *what);
extern "C" void gone(const char *what);

struct V { V() { step("V"); } V(const V &) { step("V copy"); } ~V() { gone("V"); } int v = 1; };
struct W { W() { step("W"); } W(const W &) { step("W copy"); } ~W() { gone("W"); } int w = 2; };
struct M { M() { step("M"); } M(const M &) { step("M copy"); } ~M() { gone("M"); } };
struct N { N() { step("N"); } N(const N &) { step("N copy"); } ~N() { gone("N"); } };

struct A : virtual V { A(); ~A(); M m; };
struct B : A, virtual W { B(int); ~B(); M m; N n; };
struct Later { Later() { step("Later"); } Later(const Later &) { step("Later copy"); } ~Later() { gone("Later"); } };

#ifdef CALLEE
extern "C" int fail_at = 0;
static int steps = 0;
extern "C" void step(const char *what) {
    printf(" +%s", what);
    if (++steps == fail_at) {
        printf("!");
        throw steps;
    }
}
extern "C" void gone(const char *what) { printf(" -%s", what); }
extern "C" void restart(int at) { steps = 0; fail_at = at; }
A::A() { step("A body"); }
A::~A() { gone("A"); }
B::B(int) { step("B body"); }
B::~B() { gone("B"); }
#else
extern "C" void restart(int at);

// B as a base: its virtual bases belong to D.
struct D : B, Later {
    D() : B(1) { step("D body"); }
    ~D() { gone("D"); }
    N n;
};
// Implicit copy and move constructors over virtual bases.
struct C : virtual V, virtual W { M m; };
struct E : C, Later { N n; };
// A delegating constructor, as a complete object and as a base.
struct G : virtual V {
    G() : G(0) { step("G delegating"); }
    G(int) { step("G target"); }
    ~G() { gone("G"); }
    M m;
};
struct H : G, Later { H() { step("H body"); } ~H() { gone("H"); } };
// A function-try-block.
struct T : virtual V, virtual W {
    T() try : m() { step("T body"); } catch (int e) { printf(" [T caught %d]", e); }
    ~T() { gone("T"); }
    M m;
};
// Inline constructors of both levels.
struct I : virtual V { I() { step("I body"); } ~I() { gone("I"); } M m; };
struct J : I, virtual W { J() { step("J body"); } ~J() { gone("J"); } N n; };

template <class X> static void run(const char *name, int most, int skip = 0) {
    for (int at = 1; at <= most; ++at) {
        if (at == skip)
            continue;
        restart(at);
        printf("%s %d:", name, at);
        try {
            X x;
            printf(" |");
        } catch (int e) {
            printf(" caught %d", e);
        }
        printf("\n");
    }
}
template <class X> static void copies(const char *name, int most) {
    for (int at = 1; at <= most; ++at) {
        restart(0);
        printf("%s %d:", name, at);
        try {
            X x;
            restart(at);
            printf(" |");
            X y(x);
            printf(" |");
            X z(static_cast<X &&>(y));
            printf(" |");
        } catch (int e) {
            printf(" caught %d", e);
        }
        printf("\n");
    }
}
struct Bmost : B { Bmost() : B(0) {} };

int main() {
    run<Bmost>("B", 9);
    run<D>("D", 13);
    run<C>("C", 4);
    run<E>("E", 6);
    copies<C>("copy C", 7);
    copies<E>("copy E", 11);
    run<G>("G", 5);
    run<H>("H", 7, 4); // clang destroys V twice at 4
    run<T>("T", 5);
    run<I>("I", 4);
    run<J>("J", 7);
            return 0;
}
#endif
