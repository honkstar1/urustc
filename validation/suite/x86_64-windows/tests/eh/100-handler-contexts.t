// Handlers in templates, lambdas, destructors, noexcept functions, switches and inside handlers.
extern "C" int printf(const char *, ...);

struct S {
    int v;
    S(int v) : v(v) {}
    S(const S &o) : v(o.v + 100) { printf("copy S %d\n", v); }
    ~S() { printf("~S %d\n", v); }
};
struct Big { long long a, b, c; };
struct M { virtual ~M() {} int m = 5; };
struct N { int n = 6; };
struct MN : M, N {};

extern "C" void fire(int what);
extern "C" int run(int (*f)(int), int what);

#ifdef CALLEE
extern "C" void fire(int what) {
    if (what == 1) throw 1;
    if (what == 2) throw S(2);
    if (what == 3) throw MN();
    if (what == 4) throw 'c';
    if (what == 5) throw (const char *)"five";
    if (what == 6) throw nullptr;
}
extern "C" int run(int (*f)(int), int what) {
    try {
        return f(what);
    } catch (const S &s) {
        printf("run S %d\n", s.v);
        return -2;
    } catch (const N &n) {
        printf("run N %d\n", n.n);
        return -3;
    } catch (const char *s) {
        printf("run str %s\n", s);
        return -5;
    } catch (void *p) {
        printf("run ptr %d\n", p == 0);
        return -6;
    } catch (...) {
        printf("run other\n");
        return -4;
    }
}
#else
template <class T> static int typed(int what) {
    try {
        fire(what);
    } catch (T t) {
        return sizeof(T);
    }
    return 0;
}
static Big big(int what) {
    Big r{1, 2, 3};
    try {
        fire(what);
    } catch (int v) {
        return Big{v, 20, 30};
    }
    return r;
}
static S made(int what) {
    try {
        fire(what);
    } catch (int v) {
        return S(40 + v);
    }
    return S(50);
}
static int switched(int what) {
    int r = 0;
    for (int i = 0; i < 2; i++) {
        switch (i) {
        case 0:
            try {
                fire(what);
            } catch (int) {
                r += 1;
                break;
            }
            r += 10;
            break;
        default:
            r += 100;
        }
    }
    return r;
}
static int deep(int what) {
    S a(60);
    try {
        S b(61);
        fire(what);
    } catch (int) {
        S c(62);
        try {
            S d(63);
            fire(2);
        } catch (S &s) {
            try {
                fire(1);
            } catch (...) {
                printf("innermost %d\n", s.v);
            }
            if (what == 1) throw;
        }
    }
    return 7;
}
static int guarded(int what) noexcept {
    S a(70);
    try {
        S b(71);
        fire(what);
    } catch (int v) {
        return v;
    } catch (...) {
        return 2;
    }
    return 3;
}
struct D {
    int what;
    ~D() {
        try {
            fire(what);
        } catch (...) {
            printf("swallowed in ~D %d\n", what);
        }
    }
};
static int scoped(int what) {
    D d{what};
    try {
        D e{1};
        fire(what);
    } catch (int v) {
        D g{2};
        return v + 80;
    }
    return 8;
}
static int twice(int what) {
    int r = 0;
    {
        S a(90);
        try { fire(what); } catch (int v) { r += v; }
        S b(91);
        try { fire(what); } catch (int v) { r += v * 2; }
    }
    if (what) {
        try { fire(what); } catch (int v) { r += v * 4; } catch (...) { r += 1000; }
    }
    return r;
}
static int inner(int what) {
    auto lambda = [&](int w) {
        S s(95);
        try {
            fire(w);
        } catch (int v) {
            return v + what;
        }
        return 0;
    };
    return lambda(what);
}
static int dispatch(int what) {
    switch (what) {
    case 0: return typed<int>(1);
    case 1: return (int)big(1).a + (int)big(0).a;
    case 2: return made(1).v + made(0).v;
    case 3: return switched(1) * 1000 + switched(0);
    case 4: return deep(0) + deep(1);
    case 5: return guarded(0) * 100 + guarded(1) * 10 + guarded(2);
    case 6: return scoped(0) + scoped(1);
    case 7: return twice(1) * 10000 + twice(0);
    case 8: return inner(1);
    case 9: return typed<long>(2);
    default: fire(what - 9); return 99;
    }
}
int main() {
    for (int w = 0; w < 16; w++) printf("%d: %d\n", w, run(dispatch, w));
    return 0;
}
#endif
