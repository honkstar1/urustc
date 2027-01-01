// Handlers: nested tries, function try blocks, every way out of a handler, throws and objects in them.
extern "C" int printf(const char *, ...);

struct E {
    int v;
    E(int v) : v(v) { printf("E %d\n", v); }
    E(const E &o) : v(o.v + 1000) { printf("copy %d\n", v); }
    ~E() { printf("~E %d\n", v); }
};
struct B { int b; virtual int id() const { return b; } };
struct D : B { D(int v) { b = v; } int id() const override { return b + 500; } };
struct G {
    int n;
    ~G() { printf("~G %d\n", n); }
};

extern "C" void toss(int what);
extern "C" void relay(void (*f)(int), int what);
extern "C" int caught(void (*f)(int), int what);

#ifdef CALLEE
extern "C" void toss(int what) {
    G g{what};
    if (what == 1) throw 11;
    if (what == 2) throw E(22);
    if (what == 3) throw D(33);
    if (what == 4) { static int x = 44; throw &x; }
    if (what == 5) throw 5.5;
    if (what == 6) throw 66LL;
}

static void again() { throw; }

extern "C" void relay(void (*f)(int), int what) {
    try {
        f(what);
    } catch (...) {
        G g{900 + what};
        printf("relay %d\n", what);
        again();
    }
}

extern "C" int caught(void (*f)(int), int what) {
    try {
        relay(f, what);
        return 0;
    } catch (int v) {
        return v;
    } catch (E e) {
        return e.v;
    } catch (B &b) {
        return b.id();
    } catch (int *const &p) {
        return *p;
    } catch (double d) {
        return (int)(d * 2);
    } catch (...) {
        return -1;
    }
}
#else
static int nested(int what) {
    int seen = 0;
    try {
        G outer{100 + what};
        try {
            G inner{200 + what};
            toss(what);
        } catch (int v) {
            G h{300 + what};
            seen += v;
            if (v) throw E(v + 1);
        } catch (const E &e) {
            seen += e.v;
            throw;
        }
        try {
        } catch (...) {
            seen += 100000;
        }
    } catch (E &e) {
        seen += 2 * e.v;
        try {
            toss(1);
        } catch (int v) {
            seen += v;
        }
    } catch (const B b) {
        seen += b.b;
    } catch (...) {
        seen = -seen - 1;
    }
    return seen;
}

static int loop(int what) {
    int sum = 0;
    for (int i = 0; i < 6; i++) {
        G g{400 + i};
        try {
            G h{500 + i};
            toss(what);
            sum += 1;
        } catch (E e) {
            G k{600 + i};
            if (i == 0) continue;
            if (i == 1) goto on;
            if (i == 2) {
                try {
                    toss(2);
                } catch (E &other) {
                    sum += other.v;
                    continue;
                }
            }
            if (i == 3) {
                G l{700};
                break;
            }
            return sum + 7000;
        } catch (...) {
            sum += 5;
            if (i > 2) return sum;
        }
    on:
        sum += 10;
    }
    return sum;
}

static int none() {
    G g{1};
    try {
        return 3;
    } catch (...) {
        return 4;
    }
}

struct Holder {
    G g;
    int v;
    Holder(int what);
};
Holder::Holder(int what) try : g{800 + what}, v(what) {
    toss(what);
} catch (int x) {
    printf("ctor saw %d\n", x);
}

static int whole(int what) try {
    G g{850};
    toss(what);
    return 1;
} catch (int x) {
    return x;
}

static int value(int what) {
    G g{860};
    int r = 0;
    try {
        toss(what);
    } catch (E e) {
        struct Local { int &r; ~Local() { r += 9; } } local{r};
        r += e.v;
    }
    return r;
}

int main() {
    for (int w = 0; w < 7; w++) printf("caught %d = %d\n", w, caught(toss, w));
    for (int w = 0; w < 4; w++) printf("nested %d = %d\n", w, nested(w));
    printf("loop 0 = %d\n", loop(0));
    printf("loop 1 = %d\n", loop(1));
    printf("loop 2 = %d\n", loop(2));
    printf("none = %d\n", none());
    try {
        Holder ok(0);
        printf("holder %d\n", ok.v);
        Holder bad(1);
    } catch (int x) {
        printf("out of ctor %d\n", x);
    }
    int a = whole(0);
    printf("whole %d %d\n", a, whole(1));
    int b = value(0);
    printf("value %d %d\n", b, value(2));
    return 0;
}
#endif
