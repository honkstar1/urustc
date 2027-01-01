// std::__GetExceptionInfo gives what `throw` tells the runtime, without the
// value of its argument.
extern "C" int printf(const char *, ...);
extern "C" __declspec(noreturn) void _CxxThrowException(void *, const void *);

namespace std {
template <class E> void *__GetExceptionInfo(E);
}

struct Base { int b; };
struct Error : Base {
    int code;
    Error(int c) : code(c) { b = c + 1; }
    Error(const Error &o) : code(o.code + 100) { b = o.b; }
    ~Error() { printf("~Error %d\n", code); }
};

int raise(int what);

#ifdef CALLEE
template <class E> void raise_copy(E object) {
    _CxxThrowException(&object, std::__GetExceptionInfo(object));
}
static int evaluated;
static int once() { return ++evaluated; }
int raise(int what) {
    if (what == 0) raise_copy(41);
    if (what == 1) raise_copy(Error(7));
    if (what == 2) raise_copy("text");
    std::__GetExceptionInfo(once());
    return evaluated;
}
#else
int main() {
    for (int i = 0; i < 4; ++i) {
        try {
            printf("returned %d\n", raise(i));
        } catch (int v) {
            printf("int %d\n", v);
        } catch (const Base &b) {
            printf("base %d\n", b.b);
        } catch (const char *s) {
            printf("string %s\n", s);
        }
    }
}
#endif
