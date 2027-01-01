// `throw` and `catch` across two objects: scalars, classes, bases, pointers, rethrow.
extern "C" int printf(const char *, ...);

struct A {
    int a;
    A(int v) : a(v) {}
    A(const A &o) : a(o.a + 100) {}
    ~A() { printf("~A %d\n", a); }
};
struct B { int b; };
struct C : B, A {
    C(int v) : A(v) { b = v + 1; }
};
struct Noisy {
    int n;
    ~Noisy() { printf("~Noisy %d\n", n); }
};

extern "C" void raise_it(int what);
extern "C" int take(void (*f)(int), int what);

#ifdef CALLEE
static C global(7);
extern "C" void raise_it(int what) {
    Noisy n{what};
    if (what == 0) throw 42;
    if (what == 1) throw A(5);
    if (what == 2) throw C(8);
    if (what == 3) throw &global;
    if (what == 4) throw "text";
    if (what == 5) throw 2.5;
}

extern "C" int take(void (*f)(int), int what) {
    try {
        Noisy n{100 + what};
        f(what);
    } catch (int v) {
        printf("int %d\n", v);
        return v;
    } catch (A &r) {
        printf("A& %d\n", r.a);
        return r.a;
    } catch (const B *p) {
        printf("B* %d\n", p->b);
        return p->b;
    } catch (const char *s) {
        printf("str %s\n", s);
        return s[0];
    } catch (...) {
        printf("other\n");
        return -1;
    }
    return 0;
}
#else
static int local(int what) {
    for (int i = 0; i < 3; i++) {
        try {
            try {
                Noisy n{200 + i};
                raise_it(what);
            } catch (A a) {
                printf("A %d\n", a.a);
                if (i == 0) continue;
                if (i == 1) throw;
                break;
            }
        } catch (const A &again) {
            printf("again %d\n", again.a);
            continue;
        } catch (...) {
            printf("outer\n");
            return 7;
        }
    }
    return 1;
}

int main() {
    for (int what = 0; what < 7; what++) printf("take %d = %d\n", what, take(raise_it, what));
    for (int what = 0; what < 3; what++) printf("local %d = %d\n", what, local(what));
    return 0;
}
#endif
