// Explicit specializations of static data members are merged across objects
// on this target, and both objects see one variable. One that only its own
// object defines is there for the others, used or not.
extern "C" int printf(const char*, ...);
template <class T> struct Traits { static int count; static const char* const name; };
template <class T> int Traits<T>::count = 1;
template <class T> const char* const Traits<T>::name = "any";
template <> int Traits<int>::count = 5;
template <> const char* const Traits<int>::name = "int";
template <> int Traits<long>::count;
template <> const char* const Traits<long>::name;
int* callee_count(bool special);
const char* callee_name(bool special);
#ifdef CALLEE
template <> int Traits<long>::count = 8;
template <> const char* const Traits<long>::name = "long";
int* callee_count(bool special) { return special ? &Traits<int>::count : &Traits<char>::count; }
const char* callee_name(bool special) { return special ? Traits<int>::name : Traits<char>::name; }
#else
int main() {
  ++*callee_count(true);
  ++*callee_count(false);
  printf("special %d %d\n", Traits<int>::count, callee_count(true) == &Traits<int>::count);
  printf("general %d %d\n", Traits<char>::count, callee_count(false) == &Traits<char>::count);
  printf("names %s %s\n", callee_name(true), callee_name(false));
  printf("elsewhere %d %s\n", Traits<long>::count, Traits<long>::name);
  return 0;
}
#endif
