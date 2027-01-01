// A local object made by an immediate constructor is destroyed like any other:
// at the end of its block, on an early return, by an exception and at exit.
extern "C" int printf(const char *, ...);
struct Kept {
    int v;
    explicit consteval Kept(int x) : v(x) {}
    ~Kept() { printf("~%d ", v); }
};
struct Listed {
    int v;
    consteval Listed(int a, int b) : v(a * 10 + b) {}
    ~Listed() { printf("~L%d ", v); }
};
#ifdef CALLEE
int early(int n) {
    Kept first{1};
    if (n) return first.v;
    Listed second = {2, 3};
    Kept third(4);
    return second.v + third.v;
}
void leave() {
    Kept held{5};
    throw held.v;
}
int &once() {
    static Kept kept{6};
    return kept.v;
}
#else
int early(int);
void leave();
int &once();
int main() {
    printf("%d\n", early(1));
    printf("%d\n", early(0));
    try {
        leave();
    } catch (int v) {
        printf("caught %d\n", v);
    }
    for (int i = 0; i < 2; ++i) {
        Kept each{7};
        if (i) continue;
        printf("%d ", each.v);
    }
    printf("\n%d %d\n", once(), once());
}
#endif
