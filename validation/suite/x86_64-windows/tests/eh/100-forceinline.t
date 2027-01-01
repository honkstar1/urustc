// A __forceinline function with unwind states stays a called function; its actions run.
extern "C" int printf(const char *, ...);

struct Temp {
  int value;
  Temp(int v) : value(v) {}
  ~Temp() { printf("~Temp %d\n", value); }
};

#ifdef CALLEE
extern "C" int may_throw(int x) {
  if (x < 0)
    throw x;
  return x;
}
#else
extern "C" int may_throw(int x);

__forceinline int cleans(int x) {
  Temp t(x);
  return may_throw(x) + t.value;
}
static __forceinline int cleans_static(int x) {
  Temp t(x * 10);
  return may_throw(x);
}
__forceinline int quiet(int x) noexcept { return may_throw(x) + 1; }
struct Box {
  int base;
  __forceinline int get(int x) const {
    Temp t(base);
    return may_throw(x) + base;
  }
};
template <int N> __forceinline int templated(int x) {
  Temp t(N);
  return may_throw(x) + N;
}
__forceinline int catches(int x) {
  try {
    return may_throw(x);
  } catch (int e) {
    printf("caught inside %d\n", e);
    return 100;
  }
}
__forceinline int plain(int x) { return x * 2; }

static void run(int x) {
  try {
    Temp t(1000);
    Box box{500};
    printf("cleans %d\n", cleans(x));
    printf("static %d\n", cleans_static(x));
    printf("quiet %d\n", quiet(x < 0 ? -x : x));
    printf("templated %d\n", templated<7>(x));
    printf("catches %d %d\n", catches(x), plain(catches(x - 10)));
    printf("member %d\n", box.get(x));
  } catch (int e) {
    printf("caught %d\n", e);
  }
}

int main() {
  run(3);
  run(-4);
  try {
    cleans_static(-5);
  } catch (int e) {
    printf("caught %d\n", e);
  }
  try {
    templated<9>(-6);
  } catch (int e) {
    printf("caught %d\n", e);
  }
  try {
    Box{8}.get(-7);
  } catch (int e) {
    printf("caught %d\n", e);
  }
  return 0;
}
#endif
