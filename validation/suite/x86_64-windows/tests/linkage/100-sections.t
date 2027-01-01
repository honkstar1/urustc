// `__declspec(allocate)` places data in named sections; a `.CRT$XCU` pointer
// runs before main.
extern "C" int printf(const char *, ...);
typedef void (*init)();
extern "C" int callee_sum();
extern "C" int callee_ran();

#ifdef CALLEE
static int ran;
static void __cdecl early() { ++ran; }
#pragma section(".CRT$XCU", read)
extern "C" __declspec(allocate(".CRT$XCU")) const init callee_early = early;

#pragma section("mytab$a", read)
#pragma section("mytab$m", read)
#pragma section("mytab$z", read)
__declspec(allocate("mytab$a")) extern const int first = 0;
__declspec(allocate("mytab$z")) extern const int last = 0;
__declspec(allocate("mytab$m")) extern const int one = 100;

// Code segments only say where code goes; the pragma that restores the
// default asks nothing.
#pragma code_seg(".mycode")
static int in_code() { return 4; }
#pragma code_seg()
#pragma data_seg()

extern "C" int callee_sum() {
    int table = 0;
    for (const int *p = &first; p <= &last; ++p)
        table += *p;
    return table + in_code();
}
extern "C" int callee_ran() { return ran; }
#else
int main() {
    printf("%d %d\n", callee_sum(), callee_ran());
    return 0;
}
#endif
