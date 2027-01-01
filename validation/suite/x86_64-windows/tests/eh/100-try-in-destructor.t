// try in a destructor called with nothing in flight, in functions with and without handlers of their own
extern "C" int printf(const char *, ...);
extern "C" void fire(int what);
extern "C" int run(int what);

#ifdef CALLEE
extern "C" void fire(int what) {
    if (what == 1) throw 1;
}
#else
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
static int plain(int what) {
    D d{what};
    return 8;
}
static int guarded(int what) {
    D d{what};
    try {
        fire(what);
    } catch (int v) {
        return v + 80;
    }
    return 9;
}
extern "C" int run(int what) { return plain(what) * 100 + guarded(what); }
int main() {
    printf("%d\n", run(0));
    printf("%d\n", run(1));
    return 0;
}
#endif
