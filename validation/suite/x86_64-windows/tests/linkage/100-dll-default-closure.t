// A dllexport default constructor with parameters comes with `??_F`, which takes the object alone and passes the default arguments.
extern "C" {
int printf(const char*, ...);
void* __stdcall GetModuleHandleA(const char*);
void* __stdcall GetProcAddress(void*, const char*);
}
#ifdef CALLEE
static int next(int v) { return v * 10; }
struct Temporary {
    int v;
    Temporary(int x) : v(x) { printf("temporary %d\n", v); }
    ~Temporary() { printf("temporary gone %d\n", v); }
};
struct __declspec(dllexport) Plain { Plain(int x = 3, int y = 4); int v; };
Plain::Plain(int x, int y) : v(x * 100 + y) {}
struct __declspec(dllexport) Inline { Inline(int x = next(5)) : v(x) {} int v; };
struct __declspec(dllexport) Scoped { Scoped(const Temporary& t = Temporary(8)); int v; };
Scoped::Scoped(const Temporary& t) : v(t.v) {}
struct Shared { int s = 7; };
struct __declspec(dllexport) Based : virtual Shared { Based(int x = 2) : v(x) {} int v; };
class __declspec(dllexport) Hidden { Hidden(int x = 6); public: int v; };
Hidden::Hidden(int x) : v(x) {}
struct Member { __declspec(dllexport) Member(int x = 9); int v; };
Member::Member(int x) : v(x) {}
template<class T> struct __declspec(dllexport) Explicit { Explicit(T x = 11) : v(x) {} T v; };
template struct Explicit<int>;
template<class T> struct Instantiated { Instantiated(T x = 12) : v(x) {} T v; };
template struct __declspec(dllexport) Instantiated<int>;
// None of these has one.
struct __declspec(dllexport) NoParameters { NoParameters(); };
NoParameters::NoParameters() {}
struct __declspec(dllexport) Variadic { Variadic(...); };
Variadic::Variadic(...) {}
struct __declspec(dllexport) Required { Required(int x, int y = 1); };
Required::Required(int, int) {}
struct __declspec(dllexport) Templated { template<class T = int> Templated(T = 1) {} };
#else
struct Object { int words[8]; };
using Closure = void (*)(void*);
static Closure find(const char* name) {
    return reinterpret_cast<Closure>(GetProcAddress(GetModuleHandleA(0), name));
}
static void build(const char* label, const char* name, int word) {
    Closure closure = find(name);
    if (!closure) {
        printf("%s: none\n", label);
        return;
    }
    Object object = {};
    closure(&object);
    printf("%s %d\n", label, object.words[word]);
}
int main() {
    build("plain", "??_FPlain@@QEAAXXZ", 0);
    build("inline", "??_FInline@@QEAAXXZ", 0);
    build("temporary", "??_FScoped@@QEAAXXZ", 0);
    build("private", "??_FHidden@@AEAAXXZ", 0);
    build("member", "??_FMember@@QEAAXXZ", 0);
    build("explicit", "??_F?$Explicit@H@@QEAAXXZ", 0);
    build("instantiated", "??_F?$Instantiated@H@@QEAAXXZ", 0);
    // The vbptr, `v`, then the virtual base the closure has to build.
    build("virtual base, own", "??_FBased@@QEAAXXZ", 2);
    build("virtual base, shared", "??_FBased@@QEAAXXZ", 4);
    build("no parameters", "??_FNoParameters@@QEAAXXZ", 0);
    build("variadic", "??_FVariadic@@QEAAXXZ", 0);
    build("required", "??_FRequired@@QEAAXXZ", 0);
    build("template constructor", "??_FTemplated@@QEAAXXZ", 0);
    return 0;
}
#endif
