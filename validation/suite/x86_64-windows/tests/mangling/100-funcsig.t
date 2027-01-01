// __FUNCSIG__ has Clang's Microsoft spelling.
extern "C" int printf(const char *, ...);
extern "C" void callee_print();

#ifdef CALLEE
namespace n {
class C {};
enum E { a };
struct S {
    template <class T> static const char *f();
    template <class T> const char *m(int) const;
    static const char *s();
};
template <class T, int N> struct A {
    static const char *g();
    const char *h(T *, int) { return __FUNCSIG__; }
};
}
template <class T> const char *name() { return __FUNCSIG__; }
template <class T> const char *pretty() { return __PRETTY_FUNCTION__; }
template <class T> constexpr auto deduced() { return __FUNCSIG__; }
template <class T, int N, n::E E, bool B, class... R> const char *many(T, R...) { return __FUNCSIG__; }
template <class T> const char *n::S::f() { return __FUNCSIG__; }
template <class T> const char *n::S::m(int) const { return __FUNCSIG__; }
const char *n::S::s() { return __FUNCSIG__; }
template <class T, int N> const char *n::A<T, N>::g() { return __FUNCSIG__; }
static const char *plain(const char *const *, int (&)[3], unsigned long long, wchar_t, void (*)(int), ...) { return __FUNCSIG__; }
static const char *any(...) { return __FUNCSIG__; }
template <class T> const char *special(T) { return __FUNCSIG__; }
template <> const char *special<char>(char) { return __FUNCSIG__; }
struct V {
    const char *text;
    V() : text(__FUNCSIG__) {}
    virtual const char *v(V *) const volatile { return __FUNCSIG__; }
};
static const char *abbreviated(auto first, const auto &second) { return __FUNCSIG__; }

extern "C" void callee_print() {
    int b[3];
    n::S s;
    n::A<char, 1> instance;
    V v;
    struct Local {};
    static_assert(sizeof(__FUNCSIG__) == sizeof("void __cdecl callee_print(void)"));
    const char *all[] = {
        name<int>(), name<n::C>(), name<n::A<n::C, 3>>(), name<const wchar_t *>(), name<unsigned long long>(),
        name<n::E>(), name<Local>(), name<int (*)(char)>(), name<int n::S::*>(), pretty<n::C>(), deduced<n::S>(),
        many<char, 3, n::a, true, long, short>('a', 1l, (short)2), n::S::f<int &&>(), s.m<n::C[2]>(1), n::S::s(),
        n::A<int, -1>::g(), instance.h(nullptr, 0), plain(0, b, 1, L'a', 0), any(), special(1), special('c'),
        v.text, v.v(0), abbreviated(1, 2l), __FUNCSIG__, __FUNCTION__, __func__,
        [] { return __FUNCSIG__; }(), [](auto x) { return __FUNCSIG__; }(1),
        [](int, auto *y, auto z) { return __FUNCSIG__; }(1, &b[0], 'c')};
    for (const char *x : all)
        printf("%s\n", x);
}
#else
int main() { callee_print(); }
#endif
