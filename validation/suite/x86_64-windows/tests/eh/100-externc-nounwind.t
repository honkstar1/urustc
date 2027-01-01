// -fexternc-nounwind and nothrow attributes drop no cleanup that a throwing call needs, and noexcept(...) follows them.
extern "C" int printf(const char*, ...);
static int live;
struct Guard {
    int id;
    Guard(int i) : id(i) { ++live; }
    ~Guard() { --live; printf("~%d\n", id); }
};
extern "C" void c_plain(int);
extern "C" void c_throws(int) noexcept(false);
extern "C" __declspec(nothrow) void c_attribute(int);
__declspec(nothrow) void attribute(int);
void cxx(int);
struct Com {
    virtual __declspec(nothrow) void quiet(int);
    virtual void loud(int);
};
typedef void (*Quiet)(int) noexcept;

#ifdef CALLEE
extern "C" void c_plain(int n) { printf("c_plain %d\n", n); }
extern "C" void c_throws(int n) noexcept(false) { throw n; }
extern "C" __declspec(nothrow) void c_attribute(int n) { printf("c_attribute %d\n", n); }
__declspec(nothrow) void attribute(int n) { printf("attribute %d\n", n); }
void cxx(int n) { throw n; }
void Com::quiet(int n) { printf("quiet %d\n", n); }
void Com::loud(int n) { throw n; }
static void pointee(int n) noexcept { printf("pointee %d\n", n); }
Com* com() { static Com c; return &c; }
Quiet quiet_pointer() { return pointee; }
#else
Com* com();
Quiet quiet_pointer();
static_assert(noexcept(attribute(0)) && noexcept(c_attribute(0)) && !noexcept(c_throws(0)) && !noexcept(cxx(0)));
#ifdef NOUNWIND
static_assert(noexcept(c_plain(0)));
#endif
static void (*c_pointer)(int) = c_throws;

static void run(int which) {
    try {
        Guard a(which * 10 + 1);
        c_plain(which);
        c_attribute(which);
        attribute(which);
        com()->quiet(which);
        quiet_pointer()(which);
        Guard b(which * 10 + 2);
        if (which == 1) c_throws(which);
        if (which == 2) cxx(which);
        if (which == 3) com()->loud(which);
        if (which == 4) c_pointer(which);
        c_plain(which);
    } catch (int n) {
        printf("caught %d\n", n);
    }
}

int main() {
    for (int which = 0; which < 5; ++which) run(which);
    printf("live %d\n", live);
    return live;
}
#endif
