// Local thread_local and static variables of one inline function are each initialized once per thread or program.
extern "C" int printf(const char *, ...);
extern "C" void *CreateThread(void *, unsigned long long, unsigned long (*)(void *), void *, unsigned long, unsigned long *);
extern "C" unsigned long WaitForSingleObject(void *, unsigned long);
inline int next() { static int n; return ++n; }
inline int both()
{
    thread_local int a = next();
    static int s = next();
    thread_local int b = next();
    static int t = next();
    return a * 1000 + b * 100 + s * 10 + t;
}
#ifdef CALLEE
unsigned long other(void *)
{
    int first = both(), second = both();
    printf("thread %d %d\n", first, second);
    return 0;
}
#else
unsigned long other(void *);
int main()
{
    int first = both(), second = both();
    printf("main %d %d\n", first, second);
    WaitForSingleObject(CreateThread(0, 0, other, 0, 0, 0), 0xffffffff);
    printf("main %d\n", both());
    return 0;
}
#endif
