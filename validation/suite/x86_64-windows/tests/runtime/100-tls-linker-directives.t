// A linker option of a pragma stays apart from the one that a dynamic thread-local adds.
#pragma comment(lib, "kernel32")

#ifdef CALLEE
static int seed() { return 7; }
thread_local int counter = seed();
extern "C" int value() { return counter; }
#else
extern "C" int printf(const char*, ...);
extern "C" int value();
int main() {
    printf("%d\n", value());
    return 0;
}
#endif
