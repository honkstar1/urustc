// __try in C++: this, references, by-address and hidden-result parameters, captures, bindings, constexpr and static locals, recursion, nesting in loops.
extern "C" int printf(const char*, ...);
extern "C" unsigned long _exception_code(void);
extern "C" void fault(volatile int* p);

#ifdef CALLEE
extern "C" void fault(volatile int* p) { *p = 1; }
#else
struct Big { int a, b, c, d; int sum() const { return a + b + c + d; } };
struct Two { int x, y; };
struct Object {
    int field;
    int guarded(int& out, Big big, int depth);
};
int Object::guarded(int& out, Big big, int depth) {
        __try {
            field += big.sum();
            out = field;
            fault(nullptr);
        } __except (field > 0 && depth == 0 ? 1 : 0) {
            printf("member %08lx field %d out %d big %d\n", _exception_code(), field, out, big.a);
        }
        return field;
    }
static Big make(int n) {
    Big r{n, n, n, n};
    __try {
        r.b = 2 * n;
        fault(nullptr);
    } __except (1) {
        r.c = r.b + 1;
        return r;
    }
    return r;
}
static int recurse(int depth) {
    int here = depth * 10;
    __try {
        if (depth == 0) fault(nullptr);
        else here += recurse(depth - 1);
    } __finally {
        printf("finally %d %d\n", depth, here);
    }
    return here;
}
static int rest(int n) {
    Two two{n, n + 1};
    auto [x, y] = two;
    constexpr int k = 7;
    int total = 0;
    auto lambda = [&total, x, n]() {
        __try {
            static int calls = 40;
            total = x + ++calls + k + n;
            fault(nullptr);
        } __except (1) {
            total += 1000;
        }
    };
    for (int i = 0; i < 4; ++i) {
        lambda();
        switch (i) {
        default:
            __try {
                if (i == 1) continue;
                if (i == 2) break;
                __try {
                    total += y;
                    if (i == 3) return total + 1;
                } __finally {
                    total += 2;
                }
            } __finally {
                total += 3;
            }
        }
        total += 5;
    }
    return total;
}
int main() {
    Object object{1};
    int out = 0;
    printf("%d\n", object.guarded(out, {1, 2, 3, 4}, 0));
    __try {
        object.guarded(out, {1, 1, 1, 1}, 1);
    } __except (1) {
        printf("passed on %d %d\n", object.field, out);
    }
    Big big = make(3);
    printf("%d %d %d\n", big.a, big.b, big.c);
    __try {
        recurse(3);
    } __except (1) {
        printf("out of recursion %08lx\n", _exception_code());
    }
    printf("%d\n", rest(5));
    return 0;
}
#endif
