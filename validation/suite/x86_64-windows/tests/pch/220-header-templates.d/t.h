#pragma once
extern "C" int printf(char const*, ...);
template<class T> T later(T);
template<class T> struct Box {
  T value;
  Box(T v) : value(v) {}
  T get() const { return value; }
  T grow(int n) const { auto add = [n](T x) { return T(x + n); }; return add(value); }
  T from_unit() const;
  static int& count() { static int calls = 0; return ++calls; }
  virtual T id() const { return deep(value); }
  template<class U> static U deep(U u) { return u + later(U(1)); }
};
template<class T> auto deduced(T x) { return Box<T>{x}.grow(2); }
struct Mark { int n; };
#ifndef LATE
int lookup(Mark);
#endif
template<class T> int found(T x) { return lookup(x); }
inline int used() {
  Box<int> box{3};
  return box.get() + box.grow(4) + box.from_unit() + Box<int>::count() + int(box.id())
    + deduced(5L) + found(Mark{6});
}
inline int looked = Box<long>::count();
struct __declspec(dllexport) Exported { int held() { return Box<short>{7}.get(); } };
