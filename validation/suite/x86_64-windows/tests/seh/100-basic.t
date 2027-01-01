// __try/__except and __try/__finally: filter values, the exception code, locals across a fault, __leave and jumps out.
#define GetExceptionCode _exception_code
#define GetExceptionInformation _exception_info
#define AbnormalTermination _abnormal_termination
typedef struct { unsigned long code; unsigned long flags; } Record;
typedef struct { Record* record; void* context; } Pointers;
unsigned long _exception_code(void);
void* _exception_info(void);
int _abnormal_termination(void);
int printf(const char*, ...);

#ifdef CALLEE
void fault(volatile int* p) { *p = 1; }
#else
void fault(volatile int* p);

static int caught(int* null) {
    volatile int step = 0;
    __try {
        step = 1;
        fault(null);
        step = 2;
    } __except (step == 1 ? 1 : 0) {
        printf("caught %08lx step %d\n", GetExceptionCode(), step);
        return 10 + step;
    }
    return step;
}

static int filtered(int* null, int want) {
    int seen = 0;
    int kept = 5;
    __try {
        __try {
            kept = 6;
            fault(null);
        } __except (seen = ((Pointers*)GetExceptionInformation())->record->code == 0xC0000005u,
                    want) {
            printf("inner %08lx seen %d kept %d\n", GetExceptionCode(), seen, kept);
        }
    } __except (1) {
        printf("outer %08lx seen %d\n", GetExceptionCode(), seen);
        return 1;
    }
    return 0;
}

static void finally_of(int* null, int how, int* trace) {
    int i;
    for (i = 0; i < 3; i++) {
        __try {
            if (how == 1) return;
            if (how == 2) break;
            if (how == 3) continue;
            if (how == 4) __leave;
            if (how == 5) goto out;
            if (how == 6) fault(null);
            *trace += 100;
        } __finally {
            *trace = *trace * 10 + 1 + AbnormalTermination();
        }
    }
out:
    *trace += 5000;
}

static int value(int x) {
    int y = x;
    __try {
        __try {
            y += 1;
            return y * 2;
        } __finally {
            y += 100;
        }
    } __finally {
        printf("value y %d\n", y);
    }
    return -1;
}

static __declspec(noinline) int same_return_address(void) {
    void* outside = __builtin_return_address(0);
    void* inside = 0;
    void* nested = 0;
    __try {
        inside = __builtin_return_address(0);
        __try {
            nested = __builtin_return_address(0);
        } __finally {
        }
    } __except (1) {
    }
    return outside == inside && inside == nested;
}

static __inline __attribute__((always_inline)) int added(int* place, int by) {
    *place += by;
    return *place * 2;
}

static int always_inlined(int* null) {
    int kept = 1;
    __try {
        kept = added(&kept, 4);
        fault(null);
        kept = 0;
    } __except (added(&kept, 1) == 22) {
        kept += 100;
    }
    return kept;
}

int main(void) {
    printf("always inlined %d\n", always_inlined(0));
    printf("return address %d\n", same_return_address());
    int how;
    printf("%d\n", caught(0));
    int ok = 0;
    printf("%d\n", caught(&ok));
    printf("%d\n", filtered(0, 1));
    printf("%d\n", filtered(0, 0));
    for (how = 0; how < 7; how++) {
        int trace = 0;
        __try {
            finally_of(0, how, &trace);
        } __except (1) {
            trace += 7000;
        }
        printf("how %d trace %d\n", how, trace);
    }
    printf("%d\n", value(3));
    return 0;
}
#endif
