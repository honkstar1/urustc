// RTTI: typeid of fundamental and derived types: names, and type_info equality across the two halves.
#include "type_info.h"
extern "C" int printf(const char *, ...);
extern "C" const void *info_of(int which);
struct S {};
enum E { e };
namespace n { template <class T, int N> struct Box {}; }
#ifdef CALLEE
extern "C" const void *info_of(int which) {
  switch (which) {
  case 0: return &typeid(int);
  case 1: return &typeid(const char *);
  case 2: return &typeid(S);
  case 3: return &typeid(E);
  case 4: return &typeid(n::Box<S, 3>);
  case 5: return &typeid(int[4]);
  case 6: return &typeid(void (*)(int));
  case 7: return &typeid(double &);
  case 8: return &typeid(int S::*);
  default: return &typeid(void (S::*)(int) const);
  }
}
#else
static void check(int which, const std::type_info &mine) {
  const std::type_info &theirs = *static_cast<const std::type_info *>(info_of(which));
  printf("%s | %s same=%d other=%d before=%d hash=%d\n", mine.name(), mine.raw_name(), mine == theirs,
         mine == typeid(float), mine.before(theirs), mine.hash_code() == theirs.hash_code());
}
int main() {
  check(0, typeid(int));
  check(1, typeid(const char *));
  check(2, typeid(S));
  check(3, typeid(E));
  check(4, typeid(n::Box<S, 3>));
  check(5, typeid(int[4]));
  check(6, typeid(void (*)(int)));
  check(7, typeid(double));
  check(8, typeid(int S::*));
  check(9, typeid(void (S::*)(int) const));
  struct Local {};
  printf("%s %d\n", typeid(Local).name(), typeid(Local) == typeid(S));
  auto lambda = [] {};
  printf("%d\n", typeid(lambda) == typeid(lambda));
  return 0;
}
#endif
