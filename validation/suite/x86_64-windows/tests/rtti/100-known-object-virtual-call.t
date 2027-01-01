// RTTI
// A virtual call on an object whose class is known: the function comes out of
// the table's constant data, which starts with the class's type information.
struct Obj {
  int tag = 11;
  virtual int first(int a);
  virtual int second(int a);
};
int through(Obj *object, int a);
#ifdef CALLEE
int Obj::first(int a) { return tag + a; }
int Obj::second(int a) { return tag * a; }
int through(Obj *object, int a) { return object->second(a); }
#else
extern "C" int printf(const char *, ...);
int main() {
  Obj object, *known = &object;
  printf("%d %d %d\n", known->first(3), known->second(3), through(known, 4));
  return 0;
}
#endif
