// Outside a class, `dllimport` on a variable that names no storage class makes
// it `extern`: the declaration defines nothing, in C++ and in extern "C" code.
extern "C" int printf(const char *, ...);
struct Pair { int first, second; };
#ifdef CALLEE
__declspec(dllexport) int plain = 11;
__declspec(dllexport) Pair pair = {12, 13};
extern "C" __declspec(dllexport) int c_name = 14;
extern "C" { __declspec(dllexport) int block = 15; }
namespace inner { __declspec(dllexport) int nested = 16; }
__declspec(dllexport) int one = 17, two = 18;
__declspec(dllexport) int function(int value) { return plain + value; }
// GNU's spelling says the same.
__attribute__((dllexport)) int gnu = 19;
struct __attribute__((__dllexport__)) Class { int value = 20; int get(); static int count; };
int Class::get() { return value; }
int Class::count = 21;
#else
__declspec(dllimport) int plain;
__declspec(dllimport) Pair pair;
extern "C" __declspec(dllimport) int c_name;
extern "C" { __declspec(dllimport) int block; }
namespace inner { __declspec(dllimport) int nested; }
__declspec(dllimport) int one, two;
__declspec(dllimport) int function(int);
extern __attribute__((dllimport)) int gnu;
struct __attribute__((__dllimport__)) Class { int value = 20; int get(); static int count; };
// Declaring it again is no second definition.
__declspec(dllimport) int plain;
int main() {
  plain += 100;
  printf("%d %d %d\n", plain, pair.first, pair.second);
  printf("%d %d %d\n", c_name, block, inner::nested);
  printf("%d %d %d\n", one, two, function(1));
  printf("%d %d %d\n", gnu, Class().get(), Class::count);
}
#endif
