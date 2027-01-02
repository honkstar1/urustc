// Each element of a pack expansion has closures of its own, and both
// compilers number them alike.
extern "C" int printf(const char *, ...);

template <class T> struct Id { static constexpr int value = 0; };
template <> struct Id<int> { static constexpr int value = 1; };
template <> struct Id<double> { static constexpr int value = 2; };
template <> struct Id<long long> { static constexpr int value = 3; };
template <class T> struct Plain { using type = T; };
template <class T> struct Plain<T &> { using type = T; };
template <class T> struct Plain<T &&> { using type = T; };

struct Places {
    int *at[32];
    int count;
    int add(int *place) {
        at[count++] = place;
        return 0;
    }
};
// Its braces give two calls an order.
struct Pair {
    int first, second;
};

template <class... A> inline void each(Places &p, A &&...x) {
    ([&x] { printf("%d ", Id<typename Plain<decltype(x)>::type>::value); }(), ...);
    ([&p](auto y) { static int place = Id<A>::value; printf("%d ", place); p.add(&place); }(x), ...);
    int all[] = {[&p] { static int place = Id<A>::value; return p.add(&place) + place; }()...};
    for (int one : all)
        printf("%d ", one);
    // Two closures in one pattern.
    (Pair{[&p] { static int place = 10 + Id<A>::value; return p.add(&place) + place; }(),
      [&p] { static int place = 20 + Id<A>::value; printf("%d ", place); return p.add(&place); }()}, ...);
    [&p] { static int last = 0; p.add(&last); }();
    printf("\n");
}

template <class... A> inline auto made(Places &p, A... x) {
    return Pair{[&p, y = [&p] { static int inner = 0; return p.add(&inner); }()] { static int outer = 0; return p.add(&outer) + y; }(),
                (0 + ... + [&p, x] { static int place = 0; return p.add(&place); }())};
}

inline void places(Places &p) {
    each(p, 1, 2.0, 3ll);
    each(p, 2.0, 1);
    made(p, 1, 'c', 2.0);
}

extern "C" void callee_places(Places *p);
#ifdef CALLEE
extern "C" void callee_places(Places *p) { places(*p); }
#else
int main() {
    Places a{}, b{};
    places(a);
    callee_places(&b);
    int same = a.count == b.count;
    for (int i = 0; i != a.count; ++i) {
        same &= a.at[i] == b.at[i];
        for (int j = 0; j != i; ++j)
            same &= a.at[i] != a.at[j];
    }
    printf("%d places, %s\n", a.count, same ? "shared" : "different");
}
#endif
