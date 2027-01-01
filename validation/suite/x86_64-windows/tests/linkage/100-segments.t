// `#pragma data_seg`, `const_seg` and `bss_seg` place the data defined while
// they are in effect; a `.CRT$XCU` pointer placed so runs before main.
extern int printf(const char *, ...);
typedef void (*init)(void);
extern int callee_sum(void), callee_ran(void), callee_outside(void);

#ifdef CALLEE
static int ran;
static void early(void) { ++ran; }
#pragma section(".CRT$XCU", read)
#pragma const_seg(".CRT$XCU")
extern const init callee_early[];
const init callee_early[] = {early, early};
#pragma const_seg()

#pragma section("itab$a", read, write)
#pragma section("itab$z", read, write)
#pragma section("ctab$a", read)
#pragma section("ctab$z", read)
__declspec(allocate("itab$a")) int ifirst = 0;
__declspec(allocate("itab$z")) int ilast = 0;
__declspec(allocate("ctab$a")) const int cfirst = 0;
__declspec(allocate("ctab$z")) const int clast = 0;
#define SEG "itab$m"
#pragma data_seg(push, mine, SEG)
int one = 1;
#pragma data_seg(push, "other$m")
int elsewhere = 1000;
#pragma data_seg(pop, mine)
int outside = 5000;
#pragma data_seg("itab$m")
int two = 2;
#pragma const_seg(push, "ctab$m")
const int three = 3;
__pragma(const_seg(pop))
const int apart = 7000;
#pragma data_seg()
#pragma bss_seg("itab$m")
int zero; // tentative: not placed
#pragma bss_seg()

static int sum(const int *first, const int *last) {
    int total = 0;
    for (const volatile int *p = first; p <= last; ++p)
        total += *p;
    return total;
}
int callee_sum(void) {
    zero = 40;
    return sum(&ifirst, &ilast) * 100 + sum(&cfirst, &clast);
}
int callee_ran(void) { return ran; }
int callee_outside(void) { return outside + apart + elsewhere; }
#else
int main(void) {
    printf("%d %d %d\n", callee_sum(), callee_ran(), callee_outside());
    return 0;
}
#endif
