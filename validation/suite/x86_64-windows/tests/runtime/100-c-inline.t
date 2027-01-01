// Microsoft's C: every unit that uses an inline function emits it and the linker keeps one.
int printf(const char*, ...);
int after_plain(int);
__inline int twice(int x) { return x * 2; }
extern __inline int always(int x) { return x + 7; }
static __inline int after_plain(int x) { return x - 1; }
#ifdef CALLEE
int callee(int x) { return twice(x) + always(x) * 100 + after_plain(x) * 10000; }
int (*callee_address(void))(int) { return twice; }
#else
int callee(int x);
int (*callee_address(void))(int);
int main(void) {
    printf("%d %d\n", callee(3), twice(3) + always(3) * 100 + after_plain(3) * 10000);
    printf("one function: %d\n", callee_address() == twice);
    return 0;
}
#endif
