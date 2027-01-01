// A destructor that runs no statement, as its members' destructors do not,
// stores no vfptr, and so a final class's destructor. The class's table would
// name a virtual function that no unit defines.
extern "C" int printf(const char *, ...);

struct Base { virtual int id() const { return 1; } };
struct Trivial { int x; };
struct Empty { Trivial t; ~Empty() {} };

struct Elsewhere : Base {
    Empty member;
    Elsewhere *self() { return this; }
    int id() const override;
};

struct Last final : Base {
    ~Last() { printf("last\n"); }
    int id() const override { return 3; }
};

#ifdef CALLEE
void destroy(Elsewhere *p) { p->~Elsewhere(); }
#else
void destroy(Elsewhere *p);
int main() {
    char storage[sizeof(Elsewhere)];
    Elsewhere *p = reinterpret_cast<Elsewhere *>(storage);
    destroy(p);
    { Last last; printf("%d\n", last.id()); }
    return 0;
}
#endif
