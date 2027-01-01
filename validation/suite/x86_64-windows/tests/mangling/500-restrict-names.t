// Microsoft names keep __restrict as the first declaration writes it: every
// call and variable here links only when both compilers agree on the name.
extern "C" int printf(const char *, ...);
typedef int *__restrict RP;
struct S {
    int x;
    int q() __restrict;
    int cq() const __restrict;
    void m(const S *__restrict a, S &__restrict b, int *const c);
    template<class T> int t(T *__restrict p);
    virtual int v() __restrict;
};
template<class T> struct K { static int get(); };
extern int *__restrict gp;
extern int &__restrict gr;
extern int S::*__restrict gm;
int f1(int *__restrict p);
int f2(int *__restrict const p);
int f3(int *__restrict *p);
int f4(void (*g)(int *__restrict), int *__restrict *const __restrict z);
int f5(int &__restrict a, int &b, int &__restrict c, int &&__restrict d);
int f6(int S::*__restrict p, int (S::*q)() __restrict);
int f7(RP p, RP q, int p3[]);
int f8(int (&__restrict a)[2], int *__restrict a2[]);
int first_restrict(int *__restrict p);
int first_plain(int *p);
int *__restrict result();
template<class T> int tf(T *__restrict a, T b);

#ifdef CALLEE
static int one = 1, two = 2;
int *__restrict gp = &one;
int &__restrict gr = two;
int S::*__restrict gm = &S::x;
int S::q() __restrict { return x; }
int S::cq() const __restrict { return x + 1; }
void S::m(const S *__restrict a, S &__restrict b, int *const c) { b.x = a->x + *c; }
template<class T> int S::t(T *__restrict p) { return x + *p; }
template int S::t<int>(int *__restrict);
int S::v() __restrict { return x + 2; }
template<class T> int K<T>::get() { return sizeof(T); }
template struct K<int *__restrict>;
template struct K<int &__restrict>;
template struct K<void (*)(int *__restrict)>;
template struct K<int (S::*)() __restrict>;
int f1(int *__restrict p) { return *p + 1; }
int f2(int *__restrict const p) { return *p + 2; }
int f3(int *__restrict *p) { return **p + 3; }

int f4(void (*g)(int *__restrict), int *__restrict *const __restrict z) { g(*z); return **z; }
int f5(int &__restrict a, int &b, int &__restrict c, int &&__restrict d) { return a + b + c + d; }
int f6(int S::*__restrict p, int (S::*q)() __restrict) { S s; s.x = 5; return s.*p + (s.*q)(); }
int f7(RP p, RP q, int p3[]) { return *p + *q + p3[0]; }
int f8(int (&__restrict a)[2], int *__restrict a2[]) { return a[1] + *a2[0]; }
int first_restrict(int *p) { return *p + 6; }
int first_plain(int *__restrict p) { return *p + 7; }
int *__restrict result() { return &two; }
template<class T> int tf(T *__restrict a, T b) { return sizeof(*a) + sizeof(b); }
template int tf<int>(int *__restrict, int);
template int tf<int *>(int **__restrict, int *);
#else
int main() {
    S s, d;
    s.x = 10;
    d.x = 0;
    int a = 1, b = 2, c = 3, pair[2] = {4, 5};
    int *pa = &a;
    int *list[1] = {&c};
    s.m(&s, d, &a);
    printf("%d %d %d %d %d\n", s.q(), s.cq(), d.x, s.t(&b), s.v());
    printf("%d %d %d\n", *gp, gr, s.*gm);
    printf("%d %d %d\n", f1(&a), f2(&a), f3(&pa));
    printf("%d %d\n", f5(a, b, c, 4), f6(&S::x, &S::q));
    printf("%d %d\n", f7(&a, &b, pair), f8(pair, list));
    printf("%d %d %d\n", first_restrict(&a), first_plain(&a), *result());
    printf("%d %d\n", tf(&a, b), tf(&pa, &b));
    printf("%d %d %d %d\n", K<int *__restrict>::get(), K<int &__restrict>::get(),
           K<void (*)(int *__restrict)>::get(), K<int (S::*)() __restrict>::get());
    int z = 0, *pz = &z;
    printf("%d\n", f4([](int *p) { *p = 40; }, &pz));
    return 0;
}
#endif
