// Member pointers of a class of unknown inheritance: sizes, null, storage, comparison, conversion, .* and calls.
extern "C" int printf(const char*, ...);
struct U; // Used while incomplete: unknown inheritance, whatever the definition says.
using UD = int U::*;
using UF = int (U::*)(int);
struct VB { int q; };
struct V : virtual VB { int v; int g(int); }; // Virtual inheritance.
using VD = int V::*;
using VF = int (V::*)(int);
static_assert(sizeof(UD) == 12 && sizeof(UF) == 24, "unknown");
static_assert(sizeof(VD) == 8 && sizeof(VF) == 16, "virtual");
struct Holder { char c; UD d; UF f; };
struct Zeroed { UD d; int n; };
extern "C" {
extern UD uNull, uZero; extern UF ufNull; extern Zeroed zeroed;
void udata(int i, UD* out); UF ufunc(int i); Holder hold(int i);
int readU(U* o, UD p); int callU(U* o, UF p, int x); int sameU(UD a, UD b); int sameUF(UF a, UF b); 
int truths(UD d, UF f); U* object();
}
#ifdef CALLEE
struct B { int b; int get(int x) { return b + x; } };
struct U { int a, c; virtual int virt(int x) { return a * x; } int plain(int x) { return c + x; } };
static U theObject;
UD uNull = nullptr, uZero; UF ufNull = nullptr; Zeroed zeroed;
U* object() { theObject.a = 7; theObject.c = 11; return &theObject; }
void udata(int i, UD* out) { *out = i == 0 ? nullptr : i == 1 ? &U::a : &U::c; }
UF ufunc(int i) { return i == 0 ? nullptr : i == 1 ? &U::plain : &U::virt; }
Holder hold(int i) { Holder h{}; h.c = 'h'; udata(i, &h.d); h.f = ufunc(i); return h; }
int readU(U* o, UD p) { return o->*p; }
int callU(U* o, UF p, int x) { return (o->*p)(x); }
int sameU(UD a, UD b) { return (a == b) * 2 + (a != b); }
int sameUF(UF a, UF b) { return (a == b) * 2 + (a != b); }
int truths(UD d, UF f) { return !!d + !!f * 2 + (d == nullptr) * 16 + (f != nullptr) * 32; }
#else
static void bytes(const char* name, const void* p, int n) {
    printf("%s", name);
    for (int i = 0; i != n / 4; ++i) printf(" %d", static_cast<const int*>(p)[i]);
    printf("\n");
}
extern "C" void* __acrt_iob_func(unsigned); extern "C" int setvbuf(void*, char*, int, unsigned long long);
int main() { setvbuf(__acrt_iob_func(1), nullptr, 4, 0);
    bytes("uNull", &uNull, sizeof(UD)); bytes("uZero", &uZero, sizeof(UD));
    bytes("zeroed", &zeroed, sizeof(Zeroed));
    U* o = object();
    for (int i = 0; i != 3; ++i) {
        UD d; udata(i, &d); UF f = ufunc(i); Holder h = hold(i);
        printf("%d: d %d f %d held %c %d %d\n", i, d ? readU(o, d) : -1, f ? callU(o, f, 3) : -1, h.c, sameU(d, h.d), sameUF(f, h.f));
        bytes("d", &d, sizeof d);
        printf("truths %d\n", truths(d, f));
        for (int j = 0; j != 3; ++j)
            { Holder hj = hold(j); printf(" %d%d: %d %d\n", i, j, sameU(d, hj.d), sameUF(f, ufunc(j))); }
    }
    Holder h0 = hold(0);
    printf("null %d\n", sameU(uNull, h0.d));
    printf("global %d %d\n", !!ufNull, !!uZero);
    return 0;
}
#endif
