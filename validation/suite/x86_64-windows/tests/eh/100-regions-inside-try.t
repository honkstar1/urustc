// calls in a try before anything needs destruction: their landing pads leave more regions than the try's own
extern "C" int printf(const char *, ...);
extern "C" int fire(int what, int at);
extern "C" int run(int what);

#ifdef CALLEE
extern "C" int fire(int what, int at) {
    if (what == at) throw at;
    return at;
}
#else
struct Text {
    int at;
    Text(int what, int at) : at(at) { fire(what, at); }
    ~Text() { printf("~Text %d\n", at); }
};
struct Outer {
    ~Outer() { printf("~Outer\n"); }
};
static int plain(int what) {
    int result = 0;
    try {
        Text t(what, fire(what, 1) + 1);
        result = fire(what, 3) + t.at;
    } catch (int v) {
        printf("caught %d\n", v);
        result = v;
    }
    return result;
}
static int guarded(int what) {
    Outer outer;
    int result = 0;
    try {
        fire(what, 4);
        Text t(what, fire(what, 5) + 1);
        try {
            fire(what, 7);
            Text u(what, fire(what, 8) + 1);
            result = fire(what, 10);
        } catch (int v) {
            printf("inner %d\n", v);
            if (v == 9) throw;
            result = v;
        }
        fire(what, 11);
    } catch (int v) {
        printf("outer %d\n", v);
        result = v + 100;
    }
    return result;
}
struct Wide {
    int at;
    ~Wide() { printf("~Wide %d\n", at); }
    int get() const { return at; }
};
static Wide cast(int at) { return Wide{at}; }
static Wide make(int what, int at) {
    fire(what, at);
    return Wide{at};
}
static int temporaries(int what) {
    Outer outer;
    int result = 0;
    try {
        Wide first = make(what, cast(fire(what, 12)).get() + 1);
        result = fire(what, cast(fire(what, 14)).get() + 1) + first.get();
    } catch (int v) {
        printf("temporaries %d\n", v);
        result = v;
    }
    return result;
}
extern "C" int run(int what) {
    return (plain(what) * 1000 + guarded(what)) * 100 + temporaries(what);
}
int main() {
    for (int what = 0; what < 16; what++)
        printf("%d: %d\n", what, run(what));
    return 0;
}
#endif
