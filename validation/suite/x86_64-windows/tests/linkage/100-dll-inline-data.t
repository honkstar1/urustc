// The inline static data members of a `dllimport` class are the other image's,
// so that all images share them, and so are its constants. The halves give them
// different values, which tells whose definition a program uses.
extern "C" int printf(const char *, ...);
#ifdef CALLEE
#define API __declspec(dllexport)
#define OWN(callee, caller) callee
#else
#define API __declspec(dllimport)
#define OWN(callee, caller) caller
#endif

struct API Shared {
    static inline int count = OWN(5, 50);
    static constexpr int limit = OWN(6, 60);
    static const int size = OWN(7, 70);
};
template <class T> struct API Of {
    static inline T value = OWN(8, 80);
};
extern "C" int callee_count();

#ifdef CALLEE
template struct Of<int>;
extern "C" int callee_count() { return Shared::count + Of<int>::value; }
#else
int main() {
    const int *volatile limit = &Shared::limit;
    const int *volatile size = &Shared::size;
    printf("%d %d %d\n", Shared::count, *limit, *size);
    Shared::count = 100;
    Of<int>::value += 1000;
    printf("%d\n", callee_count());
    return 0;
}
#endif
