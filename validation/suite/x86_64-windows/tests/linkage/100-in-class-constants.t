// The initializer of a `static const` data member of an integral or
// enumeration type also defines the member, in each object that uses it.
extern "C" int printf(const char *, ...);

enum Color { red = 1, green };
enum class Size : unsigned char { small = 3 };
struct Plain {
    static const int used = 3;
    static const int defined = 4;
    static const int elsewhere;
    static const bool flag = true;
    static const Color color = green;
    static const Size size = Size::small;
    static const long long sum = used + defined;
};
// Nothing but a repetition, in both halves.
const int Plain::defined;

template <class T> struct Of {
    static const int size = sizeof(T);
    static const T value = 6;
    static const int again = 7;
};
template <class T> const int Of<T>::again;
template <> struct Of<char> {
    static const int size = 100;
};

struct __declspec(dllexport) Exported {
    static const int count = 8;
};

inline int read(const int &value) { return value; }
template <class... T> int total(const T &...values) {
    return (0 + ... + int(values));
}
extern "C" const int *callee_address();
extern "C" int callee_total();

#ifdef CALLEE
const int Plain::elsewhere = 5;
extern "C" const int *callee_address() { return &Plain::used; }
extern "C" int callee_total() {
    auto sum = [](int start) {
        return start + total(Plain::used, Plain::defined, Of<int>::size);
    };
    return sum(read(Exported::count));
}
#else
int main() {
    printf("%d %d %d\n", callee_address() == &Plain::used, *callee_address(),
           callee_total());
    const int *chosen = callee_total() ? &Plain::defined : &Plain::elsewhere;
    printf("%d %d %d\n", *chosen, read(Plain::elsewhere), *&Plain::flag);
    printf("%d\n", total(Plain::color, Plain::size, Plain::sum));
    printf("%d %d %d %d\n", read(Of<int>::size), *&Of<short>::value,
           read(Of<int>::again), read(Of<char>::size));
    printf("%d\n", *&Exported::count);
    return 0;
}
#endif
