// An exception that reaches a noexcept function calls std::terminate, here a handler that exits with success.
extern "C" int printf(const char *, ...);
extern "C" void exit(int);
extern "C" void thrower();
extern "C" void run();
extern "C" void note(const char *what);

#ifdef CALLEE

struct Log {
    ~Log() { note("destroyed"); }
};

static void inner() {
    Log a;
    thrower();
}

static void guard() noexcept {
    inner();
    note("not reached");
}

extern "C" void run() { guard(); }

#else

// The declaration of <eh.h>, which ucrt defines.
typedef void (*terminate_handler)();
extern "C" terminate_handler set_terminate(terminate_handler) noexcept;

extern "C" void thrower() { throw 1; }
extern "C" void note(const char *what) { printf("%s\n", what); }

static void done() {
    printf("terminate\n");
    exit(0);
}

int main() {
    set_terminate(done);
    try {
        run();
    } catch (int) {
        printf("wrongly caught\n");
    }
    return 1;
}

#endif
