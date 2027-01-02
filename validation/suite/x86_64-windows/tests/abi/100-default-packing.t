// A packing limit for every class without `#pragma pack`, which the pragma
// without a number goes back to. Both halves agree on the layout.
extern "C" int printf(const char *, ...);
struct Plain { char c; double d; };
#pragma pack(push, 1)
struct Tight { char c; double d; };
#pragma pack()
struct Reset { char c; double d; };
#pragma pack(8)
struct Natural { char c; double d; };
#pragma pack(pop)
struct Popped { char c; long long l; short s; };
struct alignas(16) Aligned { char c; double d; };
struct Base { virtual int f() { return c; } char c = 3; };
struct Derived : Base { char e = 4; double g = 5; int f() override { return int(c + e + g); } };
int sizes(int *out);
double read(Plain p, Tight t, Popped q, Derived *d);
#ifdef CALLEE
int sizes(int *out) {
    int all[] = {sizeof(Plain), alignof(Plain), sizeof(Tight), sizeof(Reset), sizeof(Natural),
                 sizeof(Popped), sizeof(Aligned), alignof(Aligned), sizeof(Base), sizeof(Derived)};
    for (int i : all) *out++ = i;
    return sizeof(all) / sizeof(*all);
}
double read(Plain p, Tight t, Popped q, Derived *d) { return p.d + t.d + double(q.l) + q.s + d->f(); }
#else
int main() {
    int there[16];
    int count = sizes(there);
    int here[] = {sizeof(Plain), alignof(Plain), sizeof(Tight), sizeof(Reset), sizeof(Natural),
                  sizeof(Popped), sizeof(Aligned), alignof(Aligned), sizeof(Base), sizeof(Derived)};
    for (int i = 0; i < count; i++) printf("%d%s ", there[i], there[i] == here[i] ? "" : "!");
    Derived d;
    printf("\n%g\n", read({1, 2.5}, {1, 3.5}, {1, 40, 5}, &d));
}
#endif
