// The image that exports an inline function defines it, used there or not; one that imports it defines none.
extern "C" {
int printf(const char*, ...);
void* __stdcall GetModuleHandleA(const char*);
void* __stdcall GetProcAddress(void*, const char*);
int exported();
}
#ifdef CALLEE
#define API __declspec(dllexport)
#else
#define API __declspec(dllimport)
#endif
struct API Whole {
    int value;
    Whole() : value(1) {}
    ~Whole() { value = 0; }
    int inside() const { return value * 10 + 2; }
    int outside();
    static int fixed() { return 3; }
    virtual int virtually() { return 4; }
    static inline int shared = 5;
    template <int N> int templated() { return N; }
    struct Nested { int get() { return 6; } };
};
inline int Whole::outside() { return 7; }
struct Part {
    API int member() { return 8; }
    int local() { return 9; }
};
API inline int free_function() { static int calls = 0; return ++calls; }
template <typename T> struct Pattern { API T get() { return 10; } };
#ifdef CALLEE
template struct Pattern<int>;
int exported() {
    const char* names[] = {"??0Whole@@QEAA@XZ", "??1Whole@@QEAA@XZ", "?inside@Whole@@QEBAHXZ",
                           "?outside@Whole@@QEAAHXZ", "?fixed@Whole@@SAHXZ",
                           "?virtually@Whole@@UEAAHXZ", "?shared@Whole@@2HA",
                           "?get@Nested@Whole@@QEAAHXZ", "?member@Part@@QEAAHXZ",
                           "?local@Part@@QEAAHXZ", "?free_function@@YAHXZ",
                           "?get@?$Pattern@H@@QEAAHXZ",
                           "??$templated@$0L@@Whole@@QEAAHXZ"};
    Whole().templated<11>();
    int found = free_function() << 16;
    for (int i = 0; i < 13; ++i)
        if (GetProcAddress(GetModuleHandleA(0), names[i])) found |= 1 << i;
    return found;
}
#else
int main() {
    Whole whole;
    printf("%d %d %d %d\n", whole.inside(), whole.outside(), Whole::fixed(), Whole::shared);
    Whole* pointer = &whole;
    printf("%d %d\n", pointer->virtually(), whole.templated<11>());
    printf("%d %d %d\n", Whole::Nested().get(), Part().member(), Part().local());
    int (*function)() = free_function;
    int first = free_function(), second = function();
    printf("%d %d %d\n", first, second, Pattern<int>().get());
    ++Whole::shared;
    printf("%x\n", exported());
    printf("%d %d\n", free_function(), Whole::shared);
}
#endif
