#include "h.h"
struct A { virtual ~A() {} virtual int f() { return 1; } };
struct B : virtual A { int f() override { return 2; } };
namespace { struct Local { template<class T> T get(T t) { return t; } }; }
const char *names[] = {__FILE__, "x", "y"};
int use() { B b; A *a = &b; auto l = [](auto v) { return v; }; static int once = l(3);
  try { throw Local().get(a->f()); } catch (int v) { return v + once + helper(2) + l('a'); } }
