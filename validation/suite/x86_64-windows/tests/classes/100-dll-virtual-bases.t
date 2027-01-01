// the vbase destructor of a dllimport class is the exporting half's
extern "C" int printf(const char *, ...);
#ifdef CALLEE
#define API __declspec(dllexport)
#else
#define API __declspec(dllimport)
#endif
struct B { int b = 1; virtual ~B() { printf("~B\n"); } };
struct API N : virtual B { N(); ~N(); };
// Only the destructor is exported, and nothing else here uses it.
struct D : virtual B { API virtual ~D(); int d = 2; };
#ifdef CALLEE
N::N() { printf("N\n"); }
N::~N() { printf("~N\n"); }
void user() { N n; }
D::~D() { printf("~D\n"); }
#else
int main() {
    { N n; printf("%d\n", n.b); }
    delete new N;
    { D d; printf("%d\n", d.d); }
    delete new D;
    return 0;
}
#endif
