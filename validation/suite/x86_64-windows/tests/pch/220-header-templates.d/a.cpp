#include "t.h"
template<class T> T later(T x) { return x * 100; }
template<class T> T Box<T>::from_unit() const { return value * 1000; }
int lookup(Mark m) { return m.n * 10000; }
int main() {
  printf("%d\n", used());
  printf("%d %d\n", looked, Box<long>::count());
  printf("%d %ld\n", Box<char>{1}.grow(1), deduced(40L));
  printf("%d\n", Exported{}.held());
}
