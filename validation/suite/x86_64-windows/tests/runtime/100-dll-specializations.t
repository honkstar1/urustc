// An explicit specialization of a function or class template has only the
// `dllimport` it is declared with, not its template's: the unit defines it. A
// member specialized alone stays a member of the imported class.
extern "C" int printf(const char *, ...);
#ifdef CALLEE
#define API __declspec(dllexport)
#else
#define API __declspec(dllimport)
#endif
template <int> API int function(int value);
template <class T> struct API Box { int get(int value); static int count; };
#ifdef CALLEE
template <int> int function(int value) { return value + 1; }
template <class T> int Box<T>::get(int value) { return value + 2; }
template <class T> int Box<T>::count = 3;
template <> int Box<long>::get(int value) { return value + 4; }
template API int function<1>(int);
template struct API Box<int>;
template struct API Box<long>;
#else
template <> inline int function<2>(int value) { return value + 10; }
template <> int function<3>(int value) { return value + 20; }
template <> struct Box<char> {
  int get(int value) { return value + 30; }
  static int count;
};
int Box<char>::count = 40;
template <> int Box<long>::get(int value);
int main() {
  int (*address)(int) = function<2>;
  printf("%d %d %d %d\n", function<1>(1), function<2>(1), function<3>(1),
         address(2));
  printf("%d %d\n", Box<int>().get(1), Box<int>::count);
  printf("%d %d\n", Box<char>().get(1), Box<char>::count);
  printf("%d\n", Box<long>().get(1));
}
#endif
