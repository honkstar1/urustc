// The C runtime calls wmain by its plain name; without a return it returns 0.
extern "C" int printf(const char*, ...);
int callee(int);
#ifdef CALLEE
namespace other { int wmain(int x) { return x + 1; } }
int callee(int x) { return other::wmain(x); }
#else
namespace other { int wmain(int); }
int wmain(int argc, wchar_t** argv) {
    printf("%d %d %d\n", argc, argv[0] != nullptr, callee(4) + other::wmain(5));
}
#endif
