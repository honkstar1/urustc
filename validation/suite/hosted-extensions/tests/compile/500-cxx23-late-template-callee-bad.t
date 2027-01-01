// Without a dependent argument the call is bound where it is written: error "undeclared name".
struct A { int v; };
template<class T> int pick(A a) { return Missing<int>(a); }
template<class T> int Missing(A a) { return a.v; }
int main() { return pick<int>(A{1}) - 1; }
