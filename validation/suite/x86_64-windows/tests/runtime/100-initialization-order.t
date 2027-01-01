// Inline and template variables with dynamic initializers: made and destroyed once, though both halves define them.
extern "C" {
int printf(const char*, ...);
int puts(const char*);
int callee_sum();
}
// Constant-initialized, so it is ready for every initializer.
extern "C" { inline int made = 0; }
struct Made { int v; Made(int x) : v(x + ++made * 0) { ++made; } };
struct Gone { const char* name; int v; Gone(const char* n) : name(n), v(7) { ++made; } ~Gone() { printf("destroy %s\n", name); } };
struct Kept { ~Kept() { puts("destroy kept"); } int v = 3; };
int number(int x);
extern "C" {
inline Made shared_made{40};
inline Gone shared_gone{"shared gone"};
inline int shared_int = (++made, 5);
inline Kept shared_kept;
}
template <int N> struct Holder { static Made member; };
template <int N> Made Holder<N>::member{N};
template <class T> T templated = T(sizeof(T) + (++made));
#ifdef CALLEE
extern "C" int callee_sum() {
    return shared_made.v + shared_gone.v * 100 + shared_int * 1000 + shared_kept.v * 10000 + Holder<2>::member.v * 100000 + (templated<short> > 2) * 1000000;
}
#else
int main() {
    int mine = shared_made.v + shared_gone.v * 100 + shared_int * 1000 + shared_kept.v * 10000 + Holder<1>::member.v * 100000 + (templated<int> > 4) * 1000000;
    int theirs = callee_sum();
    printf("sums %d %d\n", mine, theirs);
    printf("constructions %d\n", made);
    puts("end of main");
    return 0;
}
#endif
