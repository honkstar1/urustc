// With -fms-hotpatch each variable has an initializer of its own. They still
// run in order, once, and register their destructors; a template's and an
// inline variable are shared by both objects.

extern "C" int printf(const char *, ...);

inline int shared_made;

struct Named {
    const char *name;
    int number;
    Named(const char *n, int v) : name(n), number(v) { printf("make %s %d\n", name, number); }
    ~Named() { printf("end %s\n", name); }
};

struct Constant {
    const char *name;
    constexpr Constant(const char *n) : name(n) {}
    ~Constant() { printf("end %s\n", name); }
};

struct Shared {
    int value;
    Shared() : value(40 + ++shared_made) {}
    ~Shared() {
        if (--shared_made != 0)
            printf("a shared variable was made twice\n");
    }
};

inline Shared inline_shared;

template <class T>
struct Registry {
    static inline Named *none = nullptr;
    static int count;
};
inline int counted;
template <class T>
int Registry<T>::count = ++counted;

#ifdef CALLEE
namespace {
Named hidden("hidden", 1);
}
Named first("first", 2);
static int second = first.number + hidden.number;
Constant quiet("quiet");
Named pair_of_names[2] = {{"left", second}, {"right", second + 1}};
const Named &bound = Named("bound", pair_of_names[1].number + 1);

const char *callee_text() { return "shared literal"; }
double callee_scaled(double v) { return v * 3.5; }
const wchar_t *callee_wide() { return L"wide literal"; }

int callee_sum() {
    return second + pair_of_names[0].number + bound.number + inline_shared.value +
           Registry<int>::count;
}
#else
int callee_sum();
const char *callee_text();
double callee_scaled(double);
const wchar_t *callee_wide();
Named caller_first("caller", 10);
static int caller_second = caller_first.number * 2;

int main() {
    printf("%d %d %d\n", callee_sum(), caller_second, inline_shared.value);
    printf("%d %d %d\n", shared_made, counted, Registry<int>::count);
    printf("%d %g %d\n", callee_text() == static_cast<const char *>("shared literal"),
           callee_scaled(2) + callee_scaled(1), callee_wide()[5] == L"wide literal"[5]);
    return 0;
}
#endif
