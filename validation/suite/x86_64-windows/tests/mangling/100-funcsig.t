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

// Names that programs hash into type ids: one text a type.
#line 1 "inc/funcsig.h"  // the place of an unnamed type must not name this folder
namespace d {
template <class T> struct Alloc {};
template <int N> struct Sized {};
template <class T, int N = 3> struct C { struct In {}; static const char *f() { return __FUNCSIG__; } };
template <class T, class A = Alloc<T>> struct Vec {};
template <class T, class A = Sized<32>> struct Arr {};
template <class T, class U = T *> struct Ptr {};
template <class T, class U = const T &> struct Ref {};
template <int N, int M = N + 1> struct Next {};
template <class T, class U = T(*)(T)> struct Fn {};
template <class T> struct Holder { using type = Fn<T>; };
template <auto N = 5> struct Number {};
template <class T, int N = 1, class... R> struct Packed {};
template <class T = int, class U = char> struct All {};
template <class T, class U = int> struct Special {};
template <> struct Special<char, int> { struct In {}; };
template <class T> struct Nest {
    template <class U = T, class W = U> struct In {};
    enum U { u0, u1 };
    enum class E { a, b };
};
struct Pair { int x, y; const int *p; };
struct Bytes { char c[4]; float f; bool b; };
union Either { int i; float f; };
template <auto V> const char *value() { return __FUNCSIG__; }
struct { int a; } unnamed;
union { int a; } either;
enum { first } choice;
struct Outer { struct { int a; } member; };
inline auto shared = [] {};
int g[2];
}
template <class T> const char *id() { return __FUNCSIG__; }
template <class T> const char *id2() { return __PRETTY_FUNCTION__; }
static void names() {
    using namespace d;
    struct Local { struct M {}; };
    enum LocalEnum { le };
    struct {} a;
    struct {} b;
    auto l = [] {};
    auto generic = [](int x, auto y) { return __FUNCSIG__; };
    const char *all[] = {
        id<C<int>>(), id<C<int, 3>>(), id<C<int, 4>>(), id<C<int>::In>(), d::C<char>::f(), id<Vec<int>>(),
        id<Vec<int, Alloc<char>>>(), id<Arr<int>>(), id<Arr<int, Sized<31>>>(), id<Ptr<int>>(), id<Ref<int>>(),
        id<Next<1>>(), id<Next<2, 3>>(), id<Next<4, 4>>(), id<Fn<char, char (*)(char)>>(), id<Holder<short>::type>(),
        id<Holder<char>::type>(), id<Number<>>(), id<Number<6>>(), id<Packed<int>>(), id<All<>>(), id<All<char>>(),
        id<Special<char>>(), id<Special<char>::In>(), id<Special<long>>(), id<Nest<int>::In<>>(),
        id<Nest<int>::In<int, char>>(), value<Nest<int>::u1>(), value<Nest<int>::E::b>(),
        value<static_cast<Nest<long>::E>(1)>(),
        value<d::Pair{1, 2, nullptr}>(), value<d::Pair{0, 0, &d::g[1]}>(), value<d::Bytes{{'a', 2}, 1.5f, true}>(),
        value<d::Either{.f = 2.0f}>(), value<'\n'>(), value<static_cast<signed char>(-3)>(),
        value<static_cast<unsigned char>('a')>(), id<int (&)() noexcept>(), id<void (Local::*)() const noexcept>(),
        id<decltype(unnamed)>(), id<decltype(either)>(), id<decltype(choice)>(), id<decltype(Outer::member)>(),
        id<decltype(shared)>(), id<decltype(l)>(), id<decltype(a)>(), id<decltype(b)>(), id<C<decltype(a)> *>(),
        id<Local>(), id2<Local>(), id<Local::M>(), id<LocalEnum>(), generic(1, 'c'),
        [] { return __PRETTY_FUNCTION__; }()};
    for (const char *x : all)
        printf("%s\n", x);
}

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
    names();
}
#else
int main() { callee_print(); }
#endif
