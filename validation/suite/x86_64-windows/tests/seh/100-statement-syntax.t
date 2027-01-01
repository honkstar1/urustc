// __try statements: a dangling else, __leave from nested __try in loops, the filter's intrinsics; in all call pairings.
int printf(const char*, ...);
void RaiseException(unsigned long, unsigned long, unsigned long, const void*);
unsigned long _exception_code(void);
void* _exception_info(void);
int _abnormal_termination(void);
#ifdef CALLEE
static int seen;
static int filter(unsigned long code, void* info) {
    seen = **(unsigned long**)info == code ? (int)(code & 0xff) : -1;
    return code == 0xE0000007 ? 1 : 0;
}
int dangling(int x, int y) {
    int r = 0;
    if (x)
        __try { r = 1; if (y) RaiseException(0xE0000007, 0, 0, 0); }
        __except (1) { r = 2; }
    else
        r = 3;
    if (y)
        __try { r += 10; }
        __finally { r += 100 + _abnormal_termination(); }
    else
        r += 20;
    return r;
}
int nested(int n) {
    int r = 0;
    for (int i = 0; i < n; ++i) {
        __try {
            if (i == 3) __leave;
            __try {
                if (i == 5) __leave;
                r += 1;
            } __finally { r += 10; }
            r += 100;
        } __finally { r += 1000; }
    }
    return r;
}
int caught(unsigned long code) {
    int r = 0;
    __try {
        __try { RaiseException(code, 0, 0, 0); r = 1; }
        __except (filter(_exception_code(), _exception_info())) { r = (int)(_exception_code() & 0xff); }
    } __except (_exception_code() == 0xE0000009 ? 1 : 0) { r = -(int)(_exception_code() & 0xff); }
    return r * 100 + seen;
}
#else
int dangling(int, int);
int nested(int);
int caught(unsigned long);
int main(void) {
    for (int x = 0; x < 2; ++x)
        for (int y = 0; y < 2; ++y) printf("dangling(%d,%d)=%d\n", x, y, dangling(x, y));
    printf("nested=%d\n", nested(8));
    printf("caught=%d %d\n", caught(0xE0000007), caught(0xE0000009));
    return 0;
}
#endif
