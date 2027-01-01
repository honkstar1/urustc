// Array new and delete under Microsoft's ABI: the cookie at the start of the allocation and only for a non-trivial destructor, sized deletion, an overflowing length, zero length, virtual destructors and over-aligned elements.
extern "C" int printf(const char*, ...);
extern "C" int fflush(void*);
#define say(...) (printf(__VA_ARGS__), fflush(0))
using size_t = decltype(sizeof 0);
namespace std { enum class align_val_t : size_t {}; }
extern "C" void* malloc(size_t);
extern "C" void free(void*);
extern "C" void* _aligned_malloc(size_t, size_t);
extern "C" void _aligned_free(void*);
extern "C" __declspec(selectany) char* last = nullptr;
static int offset(const void* p) { return (int)((const char*)p - last); }
// As <new> declares them.
void* operator new(size_t); void* operator new[](size_t); void* operator new[](size_t, std::align_val_t);
void operator delete(void*) noexcept; void operator delete(void*, size_t) noexcept;
void operator delete[](void*) noexcept; void operator delete[](void*, size_t) noexcept;
void operator delete(void*, std::align_val_t) noexcept; void operator delete(void*, size_t, std::align_val_t) noexcept;
void operator delete[](void*, std::align_val_t) noexcept; void operator delete[](void*, size_t, std::align_val_t) noexcept;
#ifdef CALLEE
void* operator new(size_t n) { last = (char*)malloc(n); say("new1 %d\n", (int)n); return last; }
void operator delete(void* p) noexcept { if (p) say("delete1 %d\n", offset(p)); free(p); }
void operator delete(void* p, size_t n) noexcept { if (p) say("delete1 %d size %d\n", offset(p), (int)n); free(p); }
void* operator new[](size_t n) { say("new %d\n", (int)n); last = (char*)malloc(n ? n : 1); return last; }
void operator delete[](void* p) noexcept { if (p) say("delete %d\n", offset(p)); free(p); }
void operator delete[](void* p, size_t n) noexcept { if (p) say("delete %d size %d\n", offset(p), (int)n); free(p); }
void* operator new[](size_t n, std::align_val_t a) { say("anew %d %d\n", (int)n, (int)a); last = (char*)_aligned_malloc(n, (size_t)a); return last; }
void operator delete[](void* p, std::align_val_t a) noexcept { say("adelete %d %d\n", offset(p), (int)a); _aligned_free(p); }
void operator delete[](void* p, size_t n, std::align_val_t a) noexcept { say("adelete %d size %d %d\n", offset(p), (int)n, (int)a); _aligned_free(p); }
void operator delete(void* p, std::align_val_t a) noexcept { say("adelete1 %d\n", (int)a); _aligned_free(p); }
void operator delete(void* p, size_t n, std::align_val_t a) noexcept { say("adelete1 size %d %d\n", (int)n, (int)a); _aligned_free(p); }
#endif
inline int next;
struct D { int id; D() noexcept : id(next++) { say("D %d\n", id); } ~D() { say("~D %d\n", id); } };
struct P { int x, y; };
struct E {};
struct Two { int v; void operator delete[](void* p, size_t n) { say("two %d %d\n", offset(p), (int)n); ::operator delete[](p); } };
struct One { int v; ~One() {} void operator delete[](void* p) { say("one %d\n", offset(p)); ::operator delete[](p); } };
struct Sized { int v; ~Sized() {} void operator delete[](void* p, size_t n) { say("sized %d %d\n", offset(p), (int)n); ::operator delete[](p); } };
struct N { int v; void* operator new[](size_t n) noexcept { say("N %d\n", n == (size_t)-1); return nullptr; } };
struct V { int id; V() noexcept : id(next++) {} virtual ~V() { say("~V %d\n", id); } };
struct W : V { long long more[2]; ~W() override { say("~W\n"); } };
struct alignas(32) O { int x; O() noexcept : x(next++) {} ~O() { say("~O %d\n", x); } };
struct alignas(32) Q { int x; };
struct alignas(32) OV { int x; OV() noexcept : x(next++) {} virtual ~OV() { say("~OV %d\n", x); } };
extern "C" {
D* makeD(int n); P* makeP(int n); Two* makeTwo(int n); One* makeOne(int n); Sized* makeSized(int n); int overflow(long long n);
void dropD(D*); void dropP(P*); void dropTwo(Two*); void dropOne(One*); void dropSized(Sized*);
int* makeInts(long long n); E* makeE(int n); void dropInts(int*); void dropE(E*);
V* makeV(int n); void dropV(V*); W* makeW(int n); void dropW(W*); V* oneW(); void dropOneV(V*);
O* makeO(int n); void dropO(O*); Q* makeQ(int n); void dropQ(Q*); OV* makeOV(int n); void dropOV(OV*);
}
#ifdef CALLEE
D* makeD(int n) { return new D[n]; }
P* makeP(int n) { return new P[n]; }
Two* makeTwo(int n) { return new Two[n]; }
One* makeOne(int n) { return new One[n]; }
Sized* makeSized(int n) { return new Sized[n]; }
int overflow(long long n) { N* p = new N[n]; return p == nullptr; }
void dropD(D* p) { delete[] p; }
void dropP(P* p) { delete[] p; }
void dropTwo(Two* p) { delete[] p; }
void dropOne(One* p) { delete[] p; }
void dropSized(Sized* p) { delete[] p; }
int* makeInts(long long n) { return new int[n]; }
E* makeE(int n) { return new E[n]; }
void dropInts(int* p) { delete[] p; }
void dropE(E* p) { delete[] p; }
V* makeV(int n) { return new V[n]; }
void dropV(V* p) { delete[] p; }
W* makeW(int n) { return new W[n]; }
void dropW(W* p) { delete[] p; }
V* oneW() { return new W; }
void dropOneV(V* p) { delete p; }
O* makeO(int n) { return new O[n]; }
void dropO(O* p) { delete[] p; }
Q* makeQ(int n) { return new Q[n]; }
void dropQ(Q* p) { delete[] p; }
OV* makeOV(int n) { return new OV[n]; }
void dropOV(OV* p) { delete[] p; }
#else
static int count(const void* p) { long long c; __builtin_memcpy(&c, last, 8); return (int)c; }
int main() {
  D* d = makeD(3); say("at %d count %d\n", offset(d), count(d)); dropD(d);
  d = makeD(2); say("at %d\n", offset(d)); delete[] d;
  d = new D[2]; say("at %d count %d\n", offset(d), count(d)); dropD(d);
  d = makeD(0); say("at %d count %d\n", offset(d), count(d)); dropD(d);
  P* p = makeP(4); say("at %d\n", offset(p)); dropP(p); p = new P[3]; say("at %d\n", offset(p)); delete[] p;
  Two* t = makeTwo(5); say("at %d\n", offset(t)); dropTwo(t); t = new Two[1]; delete[] t;
  One* o = makeOne(2); say("at %d\n", offset(o)); dropOne(o); o = new One[1]; delete[] o;
  Sized* s = makeSized(2); say("at %d count %d\n", offset(s), count(s)); dropSized(s); s = new Sized[3]; delete[] s;
  say("overflow %d %d\n", overflow(0x4000000000000000ll), overflow(-1));
  int* i = makeInts(0); say("at %d\n", offset(i)); dropInts(i); dropInts(nullptr); dropD(nullptr);
  E* e = makeE(0); say("at %d\n", offset(e)); dropE(e); e = new E[3]; say("at %d\n", offset(e)); delete[] e;
  V* v = makeV(2); say("at %d count %d\n", offset(v), count(v)); dropV(v);
  v = makeV(2); delete[] v;
  v = new V[1]; dropV(v);
  v = makeV(0); say("at %d\n", offset(v)); dropV(v); v = makeV(0); delete[] v; dropV(nullptr);
  W* w = makeW(2); say("at %d count %d\n", offset(w), count(w)); dropW(w);
  w = new W[1]; dropW(w);
  v = oneW(); delete v; v = new W; dropOneV(v);
  O* a = makeO(3); say("at %d count %d\n", offset(a), count(a)); dropO(a);
  a = new O[2]; delete[] a;
  Q* q = makeQ(2); say("at %d\n", offset(q)); dropQ(q); q = new Q[2]; delete[] q;
  OV* ov = makeOV(2); say("at %d count %d\n", offset(ov), count(ov)); dropOV(ov);
  ov = new OV[1]; delete[] ov;
  ov = makeOV(0); say("at %d\n", offset(ov)); dropOV(ov);
  return 0;
}
#endif
