// __int128 across objects: parameters by address, results in XMM0, variadic, indirect and virtual calls.
typedef __int128 i128;
typedef unsigned __int128 u128;
extern "C" int printf(const char*, ...);

enum Wide : u128 { wide_low = 7, wide_high = 0x7fffffffffffffff };
struct Holder { i128 value; };
struct Base {
    i128 bias;
    i128 plain(i128 x);
    virtual i128 mixed(int a, i128 x, double d);
    static u128 twice(u128 x);
};
struct Other { virtual u128 other(u128 x); u128 shift; };
struct Both : Base, Other {
    i128 mixed(int a, i128 x, double d) override;
    u128 other(u128 x) override;
};
typedef i128 (*Binary)(i128, i128);

i128 add(int a, i128 x, int b, u128 y);
i128 sixth(i128 a, i128 b, i128 c, i128 d, i128 e, i128 f);
i128 floats(double p, i128 x, float q, u128 y, int r, i128 z);
u128 constant();
Wide next(Wide w);
Holder boxed(Holder h);
i128 sum(int count, ...);
i128 forward(i128 x, u128 y);
Binary chooser(int which);
i128 apply(Binary f, i128 a, i128 b);
Base* object();
Other* other_object();
void scale(i128& by_reference, i128 by_value);
void relay(i128& by_reference, i128 by_value);
void record(i128 value);
i128 recorded();
i128 constant_argument();

#ifdef CALLEE
i128 add(int a, i128 x, int b, u128 y) { return x + (i128)y + a + b; }
i128 sixth(i128 a, i128 b, i128 c, i128 d, i128 e, i128 f) { return a + 2 * b + 3 * c + 4 * d + 5 * e + 6 * f; }
i128 floats(double p, i128 x, float q, u128 y, int r, i128 z) { return x * 3 + (i128)y * 5 + z * 7 + (int)p + (int)q + r; }
u128 constant() { return ((u128)0x0123456789abcdefull << 64) | 0xfedcba9876543210ull; }
Wide next(Wide w) { return (Wide)((u128)w + 1); }
Holder boxed(Holder h) { h.value += 1; return h; }
i128 sum(int count, ...) {
    __builtin_va_list ap;
    __builtin_va_start(ap, count);
    i128 total = 0;
    for (int i = 0; i < count; ++i) {
        total = total * 10 + __builtin_va_arg(ap, i128);
        total += __builtin_va_arg(ap, int);
    }
    __builtin_va_end(ap);
    return total;
}
i128 forward(i128 x, u128 y) { return sum(2, x, 1, (i128)y, 2); }
static i128 minus(i128 a, i128 b) { return a - b; }
Binary chooser(int which) {
    if (which == 0) return minus;
    return [](i128 a, i128 b) -> i128 { return a * 1000 + b; };
}
i128 apply(Binary f, i128 a, i128 b) { return f(a, b) + f(b, a) * 3; }
i128 Base::plain(i128 x) { return x + bias; }
i128 Base::mixed(int a, i128 x, double d) { return x + a + (int)d + bias; }
u128 Base::twice(u128 x) { return x + x; }
u128 Other::other(u128 x) { return x + shift; }
i128 Both::mixed(int a, i128 x, double d) { return x * 2 + a + (int)d + bias; }
u128 Both::other(u128 x) { return x * 2 + shift + (u128)bias; }
static Both both;
Base* object() { both.bias = (i128)5 << 70; both.shift = (u128)9 << 80; return &both; }
Other* other_object() { object(); return &both; }
void scale(i128& by_reference, i128 by_value) { by_value *= 3; by_reference += by_value; }
void relay(i128& by_reference, i128 by_value) { scale(by_reference, by_value + 1); }
static i128 last;
void record(i128 value) { last = value; }
i128 recorded() { return last; }
i128 constant_argument() { return add(1, 5, 2, ((u128)3 << 64) | 4); }
#else
static void show(const char* what, u128 v) {
    printf("%-10s %016llx %016llx\n", what, (unsigned long long)(v >> 64), (unsigned long long)v);
}
int main() {
    i128 big = ((i128)0x1111222233334444ll << 64) | 0x5555666677778888ull;
    u128 ubig = ((u128)0x0000000100000002ull << 64) | 0xfffffffffffffff0ull;
    show("add", add(-3, big, 4, ubig));
    show("sixth", sixth(big, 2, -3, ubig, (i128)5 << 90, -big));
    show("floats", floats(2.5, big, 3.5f, ubig, -4, -77));
    show("constant", constant());
    show("next", next(wide_high));
    show("boxed", boxed(Holder{big}).value);
    show("sum", sum(3, big, 1, (i128)-2, 3, (i128)4 << 80, 5));
    show("forward", forward(big, ubig));
    i128 kept = big;
    for (int which = 0; which < 2; ++which) {
        Binary f = chooser(which);
        show("pointer", f(big, which + 9));
        show("apply", apply(f, big, -12));
    }
    show("caller-cb", apply([](i128 a, i128 b) -> i128 { return a ^ (b << 3); }, big, 99));
    Base* base = object();
    show("plain", base->plain(big));
    show("virtual", base->mixed(3, big, 8.5));
    show("static", Base::twice(ubig));
    show("thunk", other_object()->other(ubig));
    i128 (Base::*member)(i128) = &Base::plain;
    show("member", (base->*member)(-big));
    i128 (Base::*virtual_member)(int, i128, double) = &Base::mixed;
    show("vmember", (base->*virtual_member)(1, big, 2.0));
    i128 target_value = 5;
    scale(target_value, big);
    scale(target_value, kept);
    relay(target_value, big);
    show("reference", target_value);
    record(big - 9);
    show("recorded", recorded());
    show("constants", constant_argument());
    i128 running = 1;
    for (int i = 0; i < 20; ++i) running = add(i, running * 3, 1, (u128)running);
    show("loop", running);
    return 0;
}
#endif
