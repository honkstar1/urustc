// A definition with an abstract parameter type is still ill-formed: expects "abstract class type".
struct A {
    virtual void f() = 0;
};
template <class T>
struct F {
    void m(T) {}
};
void g(F<A>& f, A& a) { f.m(a); }
int main() { return 0; }
