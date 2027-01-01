// A dynamic initializer's temporaries are destroyed, and one that throws ends in std::terminate.
extern "C" int printf(const char *, ...);
extern "C" void _exit(int);
typedef void (*terminate_handler)();
extern "C" __declspec(dllimport) terminate_handler __cdecl set_terminate(terminate_handler);

#ifdef CALLEE
extern "C" int may_throw(int x) {
  if (x < 0)
    throw x;
  return x;
}
#else
extern "C" int may_throw(int x);

static int live;
struct Temp {
  int value;
  Temp(int v) : value(v) { ++live; }
  ~Temp() { --live; printf("~Temp %d\n", value); }
  int add(int b) const { return value + b; }
};

static void report() {
  printf("terminate, live %d\n", live);
  _exit(0);
}
static int installed = (set_terminate(report), 0);
static int first = Temp(1).add(may_throw(2));
static int second = Temp(3).add(may_throw(4)) + Temp(5).add(may_throw(6));
static int caught = [] {
  try {
    Temp t(7);
    return Temp(8).add(may_throw(-1));
  } catch (int e) {
    return e;
  }
}();
static int last = Temp(9).add(may_throw(-2));

int main() {
  printf("not reached %d %d %d %d %d\n", installed, first, second, caught, last);
  return 1;
}
#endif
