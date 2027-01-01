// The deleting destructor of a vftable destroys arrays only in a unit with a
// `new[]` of the class: in others it does not even name `operator delete[]`.
extern "C" int printf(const char *, ...);
extern "C" void *malloc(unsigned long long);
extern "C" void free(void *);
struct Base {
  int id;
  Base(int id = 0) : id(id) {}
  virtual ~Base() { printf("~Base %d\n", id); }
};
struct Derived : Base {
  Derived() : Base(next++) {}
  ~Derived() override { printf("~Derived %d\n", id); }
  static inline int next = 1;
};
// Nothing defines its `operator delete[]`.
struct NoArrays {
  static void *operator new(unsigned long long size) { return malloc(size); }
  static void operator delete(void *p) { printf("freed\n"); free(p); }
  static void *operator new[](unsigned long long);
  static void operator delete[](void *);
  virtual ~NoArrays() { printf("~NoArrays\n"); }
};
Base *array(int count);
Base *single();
void destroy(Base *, bool whole);
NoArrays *lone();
#ifdef CALLEE
Base *single() { return new Derived; }
Base *array(int count) { return new Derived[count]; }
NoArrays *lone() { return new NoArrays; }
void destroy(Base *b, bool whole) { if (whole) delete[] b; else delete b; }
namespace {
struct Local { virtual ~Local() { printf("~Local\n"); } };
}
void locals() { Local *p = new Local; delete p; p = new Local[2]; delete[] p; }
#else
void locals();
// This unit has the vftable but makes no arrays.
Base *here() { return new Derived; }
int main() {
  delete here();
  delete single();
  Base *many = array(3);
  delete[] static_cast<Derived *>(many);
  destroy(array(2), true);
  destroy(here(), false);
  delete lone();
  delete new NoArrays;
  locals();
}
#endif
