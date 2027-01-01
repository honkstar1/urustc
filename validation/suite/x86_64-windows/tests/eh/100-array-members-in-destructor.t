// noexcept destructors whose cleanup of array members ends in a block of its own before the terminate call
extern "C" int printf(const char *, ...);
extern "C" int fflush(void *);
extern "C" void _exit(int);
extern "C" void (*set_terminate(void (*)()))();
extern "C" void fire(int what);
extern "C" int dead;

#ifdef CALLEE
int dead = 0;
extern "C" void fire(int what) {
    if (what) throw what;
}
#else
struct E {
    ~E() { dead++; }
};
struct Holder {
    E *owned[3] = {};
    E first[40], third[2], fourth[2], fifth[2], sixth[2], seventh[2], eighth[2], ninth[2], tenth[2];
    E second[2];
    int what = 0;
    ~Holder() {
        for (int i = 0; i < 3; i++)
            if (owned[i])
                delete owned[i];
        fire(what);
    }
};
struct Caught {
    E first[3];
    int what = 0;
    ~Caught() {
        try {
            fire(what);
        } catch (int v) {
            printf("caught %d\n", v);
        }
    }
};
static void report() {
    printf("terminate after %d destroyed\n", dead);
    fflush(0);
    _exit(0);
}
int main() {
    {
        Holder h;
        h.owned[1] = new E;
    }
    printf("%d destroyed\n", dead);
    {
        Caught c;
        c.what = 5;
    }
    printf("%d destroyed\n", dead);
    set_terminate(report);
    {
        Holder h;
        h.owned[0] = new E;
        h.what = 1;
    }
    printf("not reached\n");
    return 1;
}
#endif
