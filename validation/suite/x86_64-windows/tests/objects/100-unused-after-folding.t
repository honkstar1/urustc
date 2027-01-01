// A constructor whose object becomes constant data leaves no function behind,
// so that what only the function names needs no definition.
extern "C" int printf(const char *, ...);
int value();
#ifdef CALLEE
int undefined_helper(int);
struct Folded {
    int v;
    constexpr Folded(int a) : v(a < 0 ? undefined_helper(a) : a) {}
};
static Folded object(7);
inline int undefined_user(int a) { return undefined_helper(a); }
static int unused_internal(int a) { return undefined_user(a); }
int value() { return object.v; }
#else
int main() { printf("%d\n", value()); }
#endif
