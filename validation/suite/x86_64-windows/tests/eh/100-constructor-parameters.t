// a constructor destroys its by-value parameters after the members and bases it has built when it unwinds
extern "C" int printf(const char *, ...);
extern "C" void fire(int what, int at);
extern "C" int run(int what);

#ifdef CALLEE
extern "C" void fire(int what, int at) {
    if (what == at) throw at;
}
#else
static int live;
struct Param {
    int n;
    Param(int n) : n(n) { live++; }
    Param(const Param &other) : n(other.n) { live++; }
    ~Param() { live--; printf("~P%d ", n); }
};
struct Noisy {
    int n;
    Noisy(int n, int what, int at) : n(n) { fire(what, at); }
    ~Noisy() { printf("~N%d ", n); }
};
struct Base {
    Noisy first;
    Base(int what, int at) : first(0, what, at) {}
};
struct Element {
    Element() {}
    ~Element() { printf("~E "); }
};
struct Object : Base {
    Element elements[3];
    Noisy member;
    Object(Param p, int what, Param q) : Base(what, 1), member(1, what, 2) {
        for (int c = 0; c < 3; ++c) {
            if (c & 1) {
                Noisy local(2, what, 3);
                for (int i = 0; i < 2; i++)
                    if (c & (1 << i))
                        fire(what, 4);
            }
            fire(what, 5 + c);
        }
        try {
            Noisy inner(3, what, 8);
            fire(what, 9);
        } catch (long) {
        }
        fire(what, 10);
    }
};
struct Bare {
    Noisy only;
    Bare(Param p, int what) : only(4, what, 11) { fire(what, 12); }
};
struct Delegating {
    Noisy member;
    Delegating(Param p, int what) : member(5, what, 13) { fire(what, 14); }
    Delegating(Param p, Param q, int what) : Delegating(Param(q.n + 1), what) { fire(what, 15); }
};
struct Tried : Base {
    Noisy member;
    Tried(Param p, int what, Param q) try : Base(what, 16), member(6, what, 17) {
        fire(what, 18);
    } catch (int v) {
        printf("handler %d with %d %d ", v, p.n, q.n);
    }
};
struct Root {
    Noisy root;
    Root(int what) : root(7, what, 19) {}
};
struct Left : virtual Root {
    Noisy left;
    Left(Param p, int what) : Root(what), left(8, what, 20) { fire(what, 21); }
};
struct Derived : Left {
    Noisy own;
    Derived(Param p, int what) : Root(what), Left(Param(p.n + 1), what), own(9, what, 22) {
        fire(what, 23);
    }
};
template <class T, class... A>
static void make(A... a) {
    try {
        T object(a...);
        printf("built ");
    } catch (int v) {
        printf("caught %d ", v);
    }
    printf("| ");
}
extern "C" int run(int what) {
    make<Object>(Param(1), what, Param(2));
    make<Bare>(Param(3), what);
    make<Delegating>(Param(4), what);
    make<Delegating>(Param(5), Param(6), what);
    make<Tried>(Param(8), what, Param(9));
    make<Left>(Param(10), what);
    make<Derived>(Param(11), what);
    return live;
}
int main() {
    for (int what = 0; what < 24; what++) {
        int left = run(what);
        printf("\n%d: live %d\n", what, left);
    }
    return 0;
}
#endif
