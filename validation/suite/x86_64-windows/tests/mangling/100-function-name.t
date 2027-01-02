// __FUNCTION__ names the scopes of the function, and joins string literals.
extern "C" int printf(const char *, ...);
extern "C" void callee_print();

#ifdef CALLEE
#define WIDE2(x) L##x
#define WIDE(x) WIDE2(x)
static void put(const char *name) { printf("%s\n", name); }
static void put(const wchar_t *name) { printf("%ls\n", name); }
namespace n {
struct S {
    S() { put(__FUNCTION__); }
    ~S() { put(__FUNCTION__); }
    const char *member(int) { return __FUNCTION__; }
    static const char *shared() { return __FUNCTION__; }
    const char *plain() const { return __func__; }
    const char *operator+(int) { return __FUNCTION__; }
    operator const char *() { return __FUNCTION__; }
    struct Inner {
        const char *get() { return __FUNCTION__; }
    };
    template <class T> const char *generic() { return __FUNCTION__; }
    friend const char *befriended(S *) { return __FUNCTION__; }
};
template <class T, int N = 3> struct C {
    C() { put(__FUNCTION__); }
    const char *member() { return __FUNCTION__; }
    template <class U> const char *generic(U) { return __FUNCTION__; }
};
template <class T> const char *function(T) { return __FUNCTION__; }
}
namespace {
struct Hidden {
    const char *member() { return __FUNCTION__; }
};
}
inline namespace v1 {
struct Versioned {
    const char *member() { return __FUNCTION__; }
};
}
struct W {
    const wchar_t *wide() { return WIDE(__FUNCTION__); }
    const wchar_t *wide_signature() { return WIDE(__FUNCSIG__); }
    const wchar_t *joined() { return L"\"" WIDE(__FUNCTION__) L": x\\"; }
    const wchar_t *mixed() { return "(" WIDE(__FUNCTION__) ")"; }
    const char *narrow() { return "[" __FUNCTION__ "]"; }
    const char *signature() { return "<" __FUNCSIG__ ">"; }
    template <class T> const char *generic(T) { return "{" __FUNCTION__ "}"; }
    const char *lambda() {
        return [] { return __FUNCTION__; }();
    }
    const char *inside() {
        return [](auto) {
            struct L {
                const char *get() { return __FUNCTION__; }
            };
            return L().get();
        }(1);
    }
};
auto global = [] { return __FUNCTION__; };

extern "C" void callee_print() {
    struct Local {
        const char *member() { return __FUNCTION__; }
    };
    static_assert(sizeof(__FUNCTION__) == sizeof("callee_print"));
    n::S s;
    n::C<int> c;
    W w;
    const char *names[] = {
        s.member(1), n::S::shared(), s.plain(), s + 1, static_cast<const char *>(s), n::S::Inner().get(),
        s.generic<int>(), befriended(&s), c.member(), c.generic('a'), n::C<char, 4>().member(), n::function(1),
        Hidden().member(), Versioned().member(), w.narrow(), w.signature(), w.generic(1), w.lambda(), w.inside(),
        global(), Local().member(), __FUNCTION__};
    for (const char *name : names)
        put(name);
    const wchar_t *wide[] = {w.wide(), w.wide_signature(), w.joined(), w.mixed()};
    for (const wchar_t *name : wide)
        put(name);
}
#else
int main() { callee_print(); }
#endif
