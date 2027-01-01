// Virtual bases in Microsoft's ABI: delegating and inherited constructors, values, statics, members and arrays.
extern "C" int printf(const char*, ...);
inline void* operator new(decltype(sizeof(0)), void* p) noexcept { return p; }

struct V {
    int v;
    V() : v(1) {}
    V(int x) : v(x) {}
    V(const V& o) : v(o.v + 1) {}
    virtual ~V() { printf("~V%d ", v); }
    virtual int get() { return v; }
    int plain() { return v * 2; }
};
struct M : virtual V {
    int m;
    M() : M(5) { printf("M() "); }
    M(int x) : V(x + 100), m(x) { printf("M(%d:%d) ", x, v); }
    ~M() override { printf("~M "); }
    int get() override { return m + v; }
};
struct N : M {
    using M::M;
    int n = 9;
};
struct Holder {
    M first;
    int after = 3;
};
struct Plain : virtual V {
    int p = 4;
};

#ifdef CALLEE
extern "C" int take(M m) { return m.get() + m.v; }
extern "C" M give(int x) { return M(x); }
extern "C" int through(V& v) { return v.get() * 10 + v.v; }
extern "C" void destroy(M* m) { delete m; printf("\n"); }
static M global(7);
extern "C" V* global_object() {
    static M local(9);
    return local.v == 109 ? &global : nullptr;
}
#else
extern "C" int take(M);
extern "C" M give(int);
extern "C" int through(V&);
extern "C" void destroy(M*);
extern "C" V* global_object();

static void values() {
    M a;
    printf("\n%d %d %d\n", a.v, a.m, through(a));
    N n(2);
    printf("\n%d %d %d\n", n.get(), n.n, n.plain());
    printf("%d\n", take(a));
    M b = give(3);
    printf("\n%d %d\n", b.get(), through(b));
}

int main() {
    values();
    printf("\nglobal %d %d\n", global_object()->get(), global_object()->v);
    {
        Holder h;
        printf("\nholder %d %d %d\n", h.first.get(), h.after, through(h.first));
        M pair[2] = {M(11), M(12)};
        printf("\npair %d %d\n", pair[0].get(), pair[1].v);
        Plain p;
        Plain q = p;
        printf("plain %d %d %d\n", p.v, q.v, q.p);
    }
    printf("\n");
    alignas(16) static char room[sizeof(M)];
    M* placed = new (room) M(6);
    printf("\n");
    placed->~M();
    printf("\n");
    destroy(new N(8));
    V* w = new M(13);
    printf("\n%d\n", w->get());
    delete w;
    printf("\n");
    return 0;
}
#endif
