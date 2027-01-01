// `__forceinline` is substituted at every optimization level, and a body that
// cannot be substituted is called.
extern "C" int printf(const char *, ...);

__forceinline int forced_free(int value) { return value * 3 + 1; }
static __forceinline int forced_static(int value) { return value - 7; }

template <class T, int N> struct Array {
    T data[N];
    __forceinline Array() : data{} {}
    __forceinline T &forced_index(int i) { return data[i]; }
    __forceinline const T &forced_index(int i) const { return data[i]; }
    template <class U> __forceinline U forced_sum(U start) const {
        for (int i = 0; i < N; ++i)
            start += U(data[i]);
        return start;
    }
};

template <class T> __forceinline T forced_generic(T value) { return value + value; }
template <> __forceinline int forced_generic<int>(int value) { return value * 5; }

struct Shape {
    virtual ~Shape() {}
    virtual int sides() const { return 0; }
    __forceinline int forced_twice() const { return sides() * 2; }
};
struct Square final : Shape {
    __forceinline int sides() const override { return 4; }
};

// A body that calls itself cannot be wholly substituted.
__forceinline int recursive(int n) { return n < 2 ? n : recursive(n - 1) + recursive(n - 2); }

__forceinline int variadic(int count, ...) {
    __builtin_va_list list;
    __builtin_va_start(list, count);
    int sum = 0;
    while (count--)
        sum += __builtin_va_arg(list, int);
    __builtin_va_end(list);
    return sum;
}

struct Noisy {
    int id;
    ~Noisy() { printf("~%d\n", id); }
};
__forceinline int with_destructor(int id) {
    Noisy noisy{id};
    printf("in %d\n", id);
    return id + 1;
}

// One whose address is taken is also a function of its own.
__forceinline int pointed(int value) { return value ^ 21; }

static void body() {
    Array<int, 4> a;
    const Array<int, 4> &c = a;
    for (int i = 0; i < 4; ++i)
        a.forced_index(i) = forced_free(i) + forced_static(i);
    printf("%d %d %lld\n", c.forced_index(1), c.forced_index(3), c.forced_sum(1LL));
    printf("%d %g\n", forced_generic(4), forced_generic(1.25));
    Square square;
    Shape &shape = square;
    printf("%d %d %d\n", square.sides(), shape.sides(), shape.forced_twice());
    printf("%d %d %d\n", recursive(10), variadic(3, 4, 5, 6), with_destructor(8));
    int (*pointer)(int) = pointed;
    printf("%d\n", pointer(3) + pointed(4));
}

void other();
#ifdef CALLEE
// Only the function itself is exported, not the copy made for its callers.
int start() { return 30; }
struct __declspec(dllexport) Exported {
    __forceinline int next(int step) {
        static int count = start();
        return count += step;
    }
    int twice(int step);
};
int Exported::twice(int step) { next(step); return next(step); }
void other() {
    body();
    printf("%d\n", Exported().twice(6));
}
#else
int main() {
    body();
    other();
}
#endif
