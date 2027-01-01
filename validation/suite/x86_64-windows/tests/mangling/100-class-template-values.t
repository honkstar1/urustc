// Template arguments of class type and addresses inside objects are spelled in full in symbol names.
extern "C" int printf(const char*, ...);
typedef decltype(nullptr) Null;
typedef decltype(sizeof 0) Size;
struct P { int x; short y; bool b; };
struct D : P { int z; };
struct Empty {};
struct DD : Empty, P {};
struct Q { P p; int a[2]; const int* q; double d; P& r; };
struct Conv { int k; constexpr Conv(int k) : k(k) {} };
enum class C { a, b };
struct M { int P::*m; C c; unsigned long long u; signed char s; float f; const char* n; int (*fp)(); Null z; };
struct F { int f() { return 1; } virtual int v() { return 2; } int q; };
struct MF { int (F::*m)(); int (F::*n)(); int F::*d; };
union N { int i; float f; };
struct Bits { int a : 3; unsigned b : 5; unsigned : 4; int c; };
struct Nest { P p[2]; Empty e; int k[2][2]; };
struct Empties { Empty e[2]; };
struct W { wchar_t a[3]; char16_t b; char c[3]; char8_t d; };
struct Cv { const int a; const long b; const char* const c; };
struct R { const int& a; int& b; };
struct Ptr { const int* a; const int* b; const void* c; const void* d; };
struct B1 { int q; };
struct B2 { int z; };
struct Mid : B1 { int k; };
struct MI : B2, B1 { int f() { return 3; } virtual int g() { return 4; } };
struct I { int i; B1 arr[3]; Mid f; union { int u; char v; }; };
template <Size L> struct Lit {
    char d[L]{};
    constexpr Lit(const char (&s)[L]) { for (Size i = 0; i < L; ++i) d[i] = s[i]; }
};
extern int g, ga[4];
extern P gp;
extern I gi;
int h();

template <auto V> int value();
template <P V> int of_p();
template <P V> const P* object();
template <Lit V> int text();
template <int P::*V> int data();
template <int (F::*V)()> int member();
template <int* V> int pointer();
template <int& V> int reference();
template <Lit V> inline constexpr const char* kept = V.d;
template <Lit V> inline int counter = sizeof(V.d);

#define VALUES(X) \
    X(value<P{1, 2, true}>) X(value<P{5, 6}>) X(value<P{}>) X(value<Conv(7)>) X(value<Conv(-7)>) X(value<Empty{}>) \
    X(value<D{{1, 2, true}, 9}>) X(value<DD{{}, {1}}>) X(value<Q{{1, 2, true}, {3, 4}, &g, 2.5, gp}>) \
    X(value<M{&P::x, C::b, ~0ull, -3, 1.5f, nullptr, h, nullptr}>) X(value<M{}>) \
    X(value<MF{&F::f, &F::v, &F::q}>) X(value<MF{}>) X(value<N{5}>) X(value<N{.f = 1.0f}>) X(value<Bits{-1, 7, 9}>) \
    X(value<Nest{{{1}, {2}}, {}, {{1, 2}, {3, 4}}}>) X(value<Empties{}>) X(value<W{L"ab", u'x', "hi", u8'z'}>) \
    X(value<Cv{1, 2, nullptr}>) X(value<R{ga[2], gi.i}>) X(value<Ptr{&ga[1], ga, &gi.arr[2], &gp}>) \
    X(value<Ptr{ga + 4, &gi.i, nullptr, &gi}>) X(value<Ptr{&gi.f.q, &gi.u, &gi.arr[1].q, &ga[3] + 1}>) \
    X(value<&ga[1]>) X(value<&gi.arr[1]>) X(value<nullptr>) X(value<&g>) \
    X(value<(int P::*)nullptr>) X(value<(int (F::*)())nullptr>) X(value<&F::f>) X(value<&F::v>) X(value<&MI::f>) X(value<&MI::g>) \
    X(of_p<P{1, 2, true}>) X(of_p<P{}>) X(text<"hello">) X(text<"help!">) X(text<"">) X(data<nullptr>) X(data<&P::x>) \
    X(member<nullptr>) X(member<&F::f>) X(member<&F::v>) X(pointer<&ga[2]>) X(pointer<&gi.arr[1].q>) X(pointer<&gi.f.q>) \
    X(pointer<&gi.f.k>) X(pointer<ga + 4>) X(pointer<nullptr>) X(pointer<&g>) X(reference<ga[2]>) X(reference<g>)

#ifdef CALLEE
int g = 1, ga[4] = {1, 2, 3, 4};
P gp = {7, 8, true};
I gi = {};
int h() { return 5; }
static int next;
template <auto V> int value() { static int id = ++next; return id; }
template <P V> int of_p() { static int id = ++next; return id + V.x; }
template <P V> const P* object() { return &V; }
template <Lit V> int text() { static int id = ++next; return id + V.d[0]; }
template <int P::*V> int data() { static int id = ++next; return id; }
template <int (F::*V)()> int member() { static int id = ++next; return id; }
template <int* V> int pointer() { static int id = ++next; return id; }
template <int& V> int reference() { static int id = ++next; return id + V; }
#define MAKE(...) template int __VA_ARGS__();
template const P* object<P{1, 2, true}>();
template const P* object<P{}>();
VALUES(MAKE)
int* counter_there() { return &counter<"same">; }
#else
int* counter_there();
template <P V> const P* object_here() { return &V; }
int main() {
#define CALL(...) printf("%d\n", __VA_ARGS__());
    VALUES(CALL)
    printf("%s %s\n", kept<"first">, kept<"other">);
    printf("%d %d\n", object<P{1, 2, true}>() == object_here<P{1, 2, true}>(), object<P{}>() == object_here<P{}>());
    counter<"same"> = 40;
    counter<"samf"> = 50;
    printf("%d\n", *counter_there());
}
#endif
