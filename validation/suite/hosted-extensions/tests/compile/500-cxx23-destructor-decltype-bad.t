// The specifier must name the object's type: "the destructor name does not name the object's type".
struct N { ~N(); };
struct M { ~M(); };
void f(N* n, M m) { n->~decltype(m)(); }
int main() { return 0; }
