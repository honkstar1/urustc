// A caller's xmm6-xmm15, rsi and rdi survive calls into functions that write them, call on, and unwind.
extern "C" int printf(const char *, ...);

struct Big {
    long long at[40];
};

extern "C" {
double leaf(double x);
long long copies(const Big *from, Big *to);
void zeroes(Big *to);
double many(double a, double b, double c, double d);
long long nest(long long n);
void thrower(int what);
int catches(int what);
void passes(int what);
int guarded(int what);
}

#ifdef CALLEE

volatile double seen_double;
volatile long long seen_integer;

double leaf(double x) { return x * 3.0 + 1.0; }

long long copies(const Big *from, Big *to) {
    *to = *from;
    return to->at[0] + to->at[39];
}

void zeroes(Big *to) { *to = Big(); }

double many(double a, double b, double c, double d) {
    double e = a + b, f = a - b, g = c + d, h = c - d, i = a * c, j = b * d, k = a + d, l = b + c;
    double m = e * g, n = f * h, o = i + j, p = k * l, q = e + h, r = f + g, s = i - j, t = k - l;
    seen_double = m;
    return e + 2 * f + 3 * g + 4 * h + 5 * i + 6 * j + 7 * k + 8 * l + m + n + o + p + q + r + s + t;
}

static long long mix(long long a, long long b) {
    seen_integer = a;
    return a * 31 + b;
}

long long nest(long long n) {
    long long a = n + 1, b = n + 2, c = n + 3, d = n + 4, e = n + 5, f = n + 6, g = n + 7, h = n + 8;
    double x = many((double)a, (double)b, (double)c, (double)d);
    long long m = mix(a, b), o = mix(c, d), p = mix(e, f), q = mix(g, h);
    Big from = {{a, b, c, d}}, to;
    return mix(m, o) + mix(p, q) + (long long)x + copies(&from, &to) + a + b + c + d + e + f + g + h;
}

struct Uses {
    long long n;
    ~Uses() { seen_integer = nest(n) + (long long)leaf((double)n); }
};

void thrower(int what) {
    Uses uses{what};
    if (what) {
        double d = many(what, 2, 3, 4);
        throw (int)d;
    }
}

int catches(int what) {
    Uses uses{what + 1};
    long long kept = nest(what);
    try {
        thrower(what);
    } catch (int value) {
        return (int)(kept + value + nest(value));
    }
    return (int)kept;
}

void passes(int what) {
    Uses uses{what + 2};
    Big from = {{what}}, to;
    copies(&from, &to);
    thrower(what);
}

static void fault(int what) {
    seen_integer = nest(what);
    if (what)
        *(volatile int *)0 = what;
}

int guarded(int what) {
    long long kept = nest(what + 3);
    __try {
        fault(what);
    } __except (1) {
        return (int)(kept + nest(1));
    }
    return (int)kept;
}

#else

volatile double in_double = 1.5;
volatile long long in_integer = 7;

template <class Call> static void keeping(const char *name, Call call) {
    double d0 = in_double, d1 = d0 + 1, d2 = d0 + 2, d3 = d0 + 3, d4 = d0 + 4, d5 = d0 + 5;
    double d6 = d0 + 6, d7 = d0 + 7, d8 = d0 + 8, d9 = d0 + 9, d10 = d0 + 10, d11 = d0 + 11;
    long long a = in_integer, b = a + 1, c = a + 2, d = a + 3, e = a + 4;
    long long f = a + 5, g = a + 6, h = a + 7, i = a + 8, j = a + 9;
    long long result = 0;
    for (int round = 0; round < 3; ++round) {
        result += call(round);
        d0 += 1; d1 += d0; d2 += d1; d3 += d2; d4 += d3; d5 += d4;
        d6 += d5; d7 += d6; d8 += d7; d9 += d8; d10 += d9; d11 += d10;
        a += 1; b += a; c += b; d += c; e += d; f += e; g += f; h += g; i += h; j += i;
    }
    printf("%s %lld kept %g %g %g %g %g %g %g %g %g %g %g %g", name, result, d0, d1, d2, d3, d4, d5, d6, d7, d8, d9,
           d10, d11);
    printf(" %lld %lld %lld %lld %lld %lld %lld %lld %lld %lld\n", a, b, c, d, e, f, g, h, i, j);
}

int main() {
    Big from = {}, to = {};
    for (int at = 0; at < 40; ++at)
        from.at[at] = at * 5;
    keeping("leaf", [](int r) { return (long long)leaf(r); });
    keeping("copies", [&](int) { return copies(&from, &to); });
    keeping("zeroes", [&](int) { zeroes(&to); return to.at[0] + to.at[39]; });
    keeping("many", [](int r) { return (long long)many(r, 2, 3, 4); });
    keeping("nest", [](int r) { return nest(r); });
    keeping("catches", [](int r) { return (long long)catches(r); });
    keeping("passes", [](int r) {
        try {
            passes(r);
        } catch (int value) {
            return (long long)value;
        }
        return -1LL;
    });
    keeping("guarded", [](int r) { return (long long)guarded(r); });
    return 0;
}

#endif
