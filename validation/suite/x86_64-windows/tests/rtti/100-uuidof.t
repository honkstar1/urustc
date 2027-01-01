// __uuidof gives clang's _GUID_ objects: one for each uuid in the whole program.
extern "C" int printf(const char *, ...);
struct _GUID { unsigned long Data1; unsigned short Data2, Data3; unsigned char Data4[8]; };

struct __declspec(uuid("00000000-0000-0000-C000-000000000046")) IUnknown {};
struct __declspec(uuid("{12345678-9abc-DEF0-1122-334455667788}")) IFoo;
struct IFoo : IUnknown {};
struct __declspec(uuid("aabbccdd-0001-0002-0304-05060708090a")) IBar;

extern "C" const _GUID *callee_guid(int i);
extern "C" const _GUID *callee_bar();

#ifdef CALLEE
extern "C" const _GUID *callee_guid(int i) {
    return i == 0 ? &__uuidof(IUnknown) : &__uuidof(IFoo);
}
extern "C" const _GUID *callee_bar() { return &__uuidof(IBar); }
#else
template <const _GUID *G> struct Tag { static unsigned long first() { return G->Data1; } };
template <class T> const _GUID &of() { return __uuidof(T); }
template <class T> void ppv(T **) {}
#define IID_PPV_ARGS(p) __uuidof(**(p)), reinterpret_cast<void **>(p)
#define WRAPPED(x) INNER(x)
#define INNER(x) (x)
static void take(const _GUID &iid, void **) { printf("ppv %08lx\n", iid.Data1); }
struct IBar : IUnknown {};

static void show(const char *what, const _GUID &g) {
    printf("%s %08lx-%04x-%04x-", what, g.Data1, g.Data2, g.Data3);
    for (int i = 0; i < 8; ++i) printf("%02x", g.Data4[i]);
    printf("\n");
}

int main() {
    IFoo *foo = nullptr;
    const IFoo *cfoo = nullptr;
    IFoo &ref = *reinterpret_cast<IFoo *>(16);
    show("IUnknown", __uuidof(IUnknown));
    show("IFoo", __uuidof(IFoo));
    show("pointer", __uuidof(foo));
    show("const pointer type", __uuidof(const IFoo *));
    show("expression", __uuidof(*cfoo));
    show("reference", _uuidof(ref));
    show("template", of<IBar>());
    show("nullptr", __uuidof(nullptr));
    show("zero", __uuidof(0));
    printf("tag %08lx\n", Tag<&__uuidof(IFoo)>::first());
    printf("wrapped %d\n", WRAPPED(&__uuidof(foo) != &__uuidof(IUnknown)));
    take(IID_PPV_ARGS(&foo));
    printf("same %d %d %d\n", callee_guid(0) == &__uuidof(IUnknown),
           callee_guid(1) == &__uuidof(IFoo), callee_bar() == &of<IBar>());
    return 0;
}
#endif
