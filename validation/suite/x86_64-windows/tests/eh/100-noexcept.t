// A function that does not throw ends the program when an exception reaches it; its normal paths run destructors.
extern "C" int printf(const char *, ...);
extern "C" void note(const char *what, int value);
extern "C" void step(int value);
extern "C" int run(int which);

#ifdef CALLEE

struct Log {
    const char *name;
    int id;
    Log(const char *n, int i) : name(n), id(i) {}
    ~Log() { note(name, id); }
};

struct Holder {
    Log member;
    Holder() noexcept : member("member", 1) { step(1); }
    ~Holder() { step(2); }
};

static void branches(int which) noexcept {
    Log a("a", which);
    if (which == 0) {
        Log b("then", 1);
        step(3);
        return;
    }
    Log c("else", 2);
    step(4);
}

static int twice(int which) noexcept {
    static int once = (step(5), 1);
    {
        Holder holder;
        branches(which);
    }
    Holder again;
    return once;
}

extern "C" int run(int which) { return twice(which); }

#else

extern "C" void note(const char *what, int value) { printf("%s %d\n", what, value); }
extern "C" void step(int value) { printf("step %d\n", value); }

int main() {
    for (int which = 0; which < 2; ++which)
        printf("result %d\n", run(which));
    return 0;
}

#endif
