// Static data that holds the address of a variable another image exports:
// the loader gives it at run time, so each object is initialized then.
// The callee half stands for the other image: it defines only the __imp_
// pointers, so a direct reference does not link.
extern "C" int printf(const char*, ...);
struct C { unsigned v; };
#ifdef CALLEE
enum E : int;
E g = (E)7; int ar[4] = { 10, 11, 12, 13 }; C ob = { 20 }; extern const C gr; const C gr = { 30 }; C dg = { 40 };
extern "C" { E* gp = &g; int* ap = ar; C* op = &ob; const C* cp = &gr; C* dp = &dg; }
#pragma comment(linker, "/alternatename:__imp_?G@@3W4E@@A=gp")
#pragma comment(linker, "/alternatename:__imp_?arr@@3PAHA=ap")
#pragma comment(linker, "/alternatename:__imp_?obj@@3UC@@A=op")
#pragma comment(linker, "/alternatename:__imp_?green@@3UC@@B=cp")
#pragma comment(linker, "/alternatename:__imp_?Green@D@@2UC@@A=dp")
#else
enum E : int;
extern __declspec(dllimport) E G; extern __declspec(dllimport) int arr[4];
extern __declspec(dllimport) C obj; extern __declspec(dllimport) const C green;
struct D { __declspec(dllimport) static C Green; };
struct S { const C& c; int k; };
struct T { E* p = &G; int i = 3; };
struct L { E& e; constexpr L(E& x) : e(x) {} };
struct V { constexpr V(const C& c, int n) : p(&c), n(n) {} const C* p; int n; };
struct K { const C* c[2]; };
struct N { S s[2]; V v; };
struct P { virtual int f() const { return e; } E& e; int x; constexpr P(E& e) : e(e), x(5) {} };
E* p2[] = { &G, nullptr };
S s1[] = { { green, 1 }, { D::Green, 2 } };
S s2 { D::Green, 2 };
T t; T ts[2];
L l(G); static L l2{G};
K k = { { &obj, &green } };
V v(obj, 1);
static const V vs[] = { V(green, 2), { D::Green, 3 } };
N n = { { { obj, 4 }, { green, 5 } }, { D::Green, 6 } };
int* const a[3] = { arr, &arr[1], arr + 3 };
const unsigned* const m[] = { &obj.v, &green.v };
P p(G);
thread_local S tl = { obj, 8 };
template<class X> struct Q { static inline const V q[2] = { { green, sizeof(X) }, { obj, 9 } }; };
inline const S in[] = { { green, 10 } };
const C* local(int i) { static const C* const table[] = { &green, nullptr, &D::Green }; return table[i]; }
unsigned automatic(int i) { const C* const table[] = { &green, &obj }; S s[] = { { obj, 1 }, { D::Green, 2 } }; return table[i]->v + s[i].c.v; }
int main()
{
	printf("%d %d\n", (int)*p2[0], p2[1] == nullptr);
	printf("%u %u %u %d\n", s1[0].c.v, s1[1].c.v, s2.c.v, s2.k);
	printf("%d %d %d %d\n", (int)*t.p, t.i, (int)*ts[1].p, ts[1].i);
	printf("%d %d\n", (int)l.e, (int)l2.e);
	printf("%u %u\n", k.c[0]->v, k.c[1]->v);
	printf("%u %u %u %d\n", v.p->v, vs[0].p->v, vs[1].p->v, vs[1].n);
	printf("%u %u %u %d\n", n.s[0].c.v, n.s[1].c.v, n.v.p->v, n.v.n);
	printf("%d %d %d\n", *a[0], *a[1], *a[2]);
	printf("%u %u\n", *m[0], *m[1]);
	printf("%d %d\n", static_cast<const P*>(&p)->f(), p.x);
	printf("%u %d\n", tl.c.v, tl.k);
	printf("%u %u %d\n", Q<short>::q[0].p->v, Q<short>::q[1].p->v, Q<short>::q[0].n);
	printf("%u %d\n", in[0].c.v, in[0].k);
	printf("%u %d %u\n", local(0)->v, local(1) == nullptr, local(2)->v);
	printf("%u %u\n", automatic(0), automatic(1));
	static_cast<C*>(&obj)->v = 21;
	printf("%u %u %u\n", v.p->v, tl.c.v, n.s[0].c.v);
}
#endif
