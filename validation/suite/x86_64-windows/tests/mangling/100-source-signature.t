// __builtin_FUNCSIG in a default argument spells the caller's whole signature.
extern "C" int printf(const char *, ...);
extern "C" void callee_print();

#ifdef CALLEE
struct Site {
    const char *name, *signature;
    int line;
    static constexpr Site here(const char *name = __builtin_FUNCTION(), const char *signature = __builtin_FUNCSIG(),
                               int line = __builtin_LINE()) {
        return {name, signature, line};
    }
};
constexpr int length(const char *text) {
    int n = 0;
    while (text[n])
        ++n;
    return n;
}
void put(Site site = Site::here()) { printf("%s | %s | %d\n", site.name, site.signature, site.line); }
namespace n {
struct S {
    int member = (put(), 1);
    S() { put(); }
    ~S() { put(); }
    int &reference(int, const char *) const {
        static int x;
        put();
        [](int) { put(); }(1);
        return x;
    }
    operator bool() const { return put(), true; }
    static void shared() noexcept { put(); }
    template <class T> void generic(T, T *) { put(); }
};
template <class T, int N> struct C {
    void plain() { put(); }
};
}
constexpr int constant() {
    constexpr Site site = Site::here();
    static_assert(length(site.signature) == sizeof(__FUNCSIG__) - 1);
    return length(__builtin_FUNCSIG());
}
static_assert(constant() == sizeof("int __cdecl constant(void)") - 1);
Site global = Site::here();

extern "C" void callee_print() {
    n::S s;
    s.reference(1, "");
    if (s)
        n::S::shared();
    s.generic(1.0, static_cast<double *>(nullptr));
    n::C<char, 3>().plain();
    printf("[%s] [%s] %s\n", global.name, global.signature, __builtin_FUNCSIG());
}
#else
int main() { callee_print(); }
#endif
