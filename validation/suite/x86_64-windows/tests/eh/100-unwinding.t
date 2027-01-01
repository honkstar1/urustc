// Destructors run in frames that a C++ exception passes: locals, temporaries, members, arrays, noexcept frames.
extern "C" int printf(const char *, ...);

extern "C" void thrower(int value);
extern "C" void run(int which);
extern "C" void note(const char *what, int value);

#ifdef CALLEE

struct Log {
    const char *name;
    int id;
    Log(const char *n, int i) : name(n), id(i) {}
    ~Log() { note(name, id); }
};

struct Pair {
    Log first;
    Log second;
    Pair(int i) : first("first", i), second("second", i) {}
};

static void simple() {
    Log a("a", 1);
    thrower(1);
    note("not reached", 0);
}

static void nested() {
    Log a("a", 2);
    {
        Log b("b", 3);
        thrower(0);
        Log c("c", 4);
        thrower(2);
    }
    note("not reached", 0);
}

static void deeper(int n) {
    Log a("deeper", n);
    if (n == 0)
        thrower(3);
    else
        deeper(n - 1);
}

static void aggregate() {
    Pair pair(7);
    Log array[3] = {{"array", 0}, {"array", 1}, {"array", 2}};
    thrower(4);
}

static void temporaries() {
    struct Use {
        Use(const Log &, const Log &) { thrower(5); }
    };
    // The braces fix the order in which the two are made.
    Use{Log("temporary", 1), Log("temporary", 2)};
}

static void looping() {
    Log outer("outer", 0);
    for (int i = 0; i < 4; ++i) {
        Log inner("inner", i);
        if (i == 2)
            thrower(6);
    }
}

static void branches(int flag) {
    Log a("a", 8);
    if (flag) {
        Log b("then", 1);
        thrower(0);
    } else {
        Log c("else", 2);
        thrower(0);
    }
    Log d("d", 9);
    thrower(7);
}

extern "C" void run(int which) {
    Log r("run", which);
    switch (which) {
    case 1: simple(); break;
    case 2: nested(); break;
    case 3: deeper(3); break;
    case 4: aggregate(); break;
    case 5: temporaries(); break;
    case 6: looping(); break;
    case 7: branches(1); break;
    case 8: branches(0); break;
    }
    note("returned", which);
}

#else

extern "C" void thrower(int value) {
    if (value != 0)
        throw value;
}

extern "C" void note(const char *what, int value) { printf("%s %d\n", what, value); }

int main() {
    for (int which = 1; which <= 8; ++which) {
        try {
            run(which);
        } catch (int value) {
            printf("caught %d\n", value);
        }
    }
    return 0;
}

#endif
