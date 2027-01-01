#include <initializer_list>
struct Ids { consteval Ids(std::initializer_list<int> in) : num(int(in.size())) {} int num; };
int use(const Ids&);
int f(int x) { return use({1, x}); }
