// The initializer of an inline variable destroys its temporaries when one of them throws.
extern "C" int printf(const char *, ...);
namespace std {
template <class T> struct initializer_list {
    const T *first;
    unsigned long long count;
    const T *begin() const { return first; }
};
}

struct Noisy {
    int value;
    Noisy(int v) : value(v) { if (v < 0) throw v; }
    Noisy(const Noisy &other) : value(other.value) {}
    ~Noisy() { printf("~%d\n", value); }
};
template <class A, class B> struct Base {
    A a;
    B b;
    template <class X, class Y> Base(X x, Y y) : a(x), b(y) {}
};
// Nothing but the initializer's cleanup names this destructor.
template <class A, class B> struct Pair : Base<A, B> {
    using Base<A, B>::Base;
    Pair(const Pair &) = default;
};
template <class T> struct Map {
    int first;
    Map(std::initializer_list<T> list) : first(list.begin()->a) { printf("made %d\n", first); }
};
struct Tables {
    static inline const Map<Pair<int, Noisy>> table = {{1, 2}, {3, 4}};
};

template <int N> struct Late {
    static int make() {
        static const Map<Pair<int, Noisy>> local = {{N, 5}, {6, N - 7}};
        return local.first;
    }
};

#ifdef CALLEE
int callee() {
    int total = Tables::table.first;
    try { total += Late<3>::make(); } catch (int thrown) { printf("caught %d\n", thrown); }
    return total;
}
#else
int callee();
int main() {
    printf("%d\n", callee());
    printf("%d\n", Late<8>::make());
    return Tables::table.first - 1;
}
#endif
