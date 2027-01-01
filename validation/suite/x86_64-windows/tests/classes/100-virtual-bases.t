// Virtual bases in Microsoft's ABI: construction order, offsets, conversions, virtual calls, diamonds and copies.
extern "C" int printf(const char*, ...);

struct A {
    int a;
    A() : a(1) { printf("A "); }
    A(const A& o) : a(o.a + 100) { printf("A(copy) "); }
    virtual ~A() { printf("~A "); }
    virtual int f() { return a; }
};
struct B : virtual A {
    int b;
    B() : b(2) { a = 20; printf("B "); }
    ~B() override { printf("~B "); }
    int f() override { return a + b; }
};
struct C : virtual A {
    int c;
    C() : c(3) { printf("C "); }
    ~C() override { printf("~C "); }
    virtual int g() { return c + a; }
};
struct D : B, C {
    int d;
    D() : d(4) { printf("D "); }
    ~D() override { printf("~D "); }
    int f() override { return a + b + c + d; }
    int g() override { return 1000 + d; }
};

#ifdef CALLEE
extern "C" D* make_d() { return new D; }
extern "C" void use_b(B* b) { A* a = b; printf("use_b %d %d %d %d\n", a->f(), b->a, b->b, (int)((char*)a - (char*)b)); }
extern "C" A* to_a(C* c) { return c; }
extern "C" void drop(A* a) { delete a; printf("\n"); }
#else
extern "C" D* make_d();
extern "C" void use_b(B*);
extern "C" A* to_a(C*);
extern "C" void drop(A*);

static void show(const char* name, A* a, void* whole) {
    printf("%s f=%d at=%d\n", name, a->f(), (int)((char*)a - (char*)whole));
}

int main() {
    printf("%d %d %d %d\n", (int)sizeof(A), (int)sizeof(B), (int)sizeof(C), (int)sizeof(D));
    {
        B b;
        printf("\n");
        show("b", &b, &b);
        use_b(&b);
        C c;
        printf("\ng=%d a=%d\n", c.g(), to_a(&c)->a);
    }
    printf("\n");
    D* d = make_d();
    printf("\n");
    show("d", d, d);
    use_b(d);
    C* c = d;
    printf("g=%d a=%d c=%d\n", c->g(), c->a, c->c);
    C* none = 0;
    printf("null %d\n", to_a(none) == 0);
    drop(to_a(d));
    D original;
    printf("\n");
    D copy(original);
    printf("\ncopy %d %d %d %d\n", copy.a, copy.b, copy.c, copy.d);
    copy.a = 7;
    original = copy;
    printf("assigned %d %d\n", original.a, original.f());
    A* heap = new B;
    printf("%d ", heap->f());
    delete heap;
    printf("\n");
    D* many = new D[2];
    printf("\n");
    delete[] many;
    printf("\n");
    return 0;
}
#endif
