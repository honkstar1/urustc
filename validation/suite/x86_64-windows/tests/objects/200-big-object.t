// More sections than a plain COFF header can number: 66000 inline functions,
// each in a COMDAT section of its own, in both halves, which the linker folds
// into one set. Symbols and relocations refer to sections above 65535.
extern "C" int printf(char const*, ...);
typedef int (*function)();
#define ONE(n) inline int f##n() { return __COUNTER__; }
#define ADDRESS(n) &f##n,
#define R10(m, n) m(n##0) m(n##1) m(n##2) m(n##3) m(n##4) m(n##5) m(n##6) m(n##7) m(n##8) m(n##9)
#define R100(m, n) R10(m, n##0) R10(m, n##1) R10(m, n##2) R10(m, n##3) R10(m, n##4) R10(m, n##5) R10(m, n##6) R10(m, n##7) R10(m, n##8) R10(m, n##9)
#define R1000(m, n) R100(m, n##0) R100(m, n##1) R100(m, n##2) R100(m, n##3) R100(m, n##4) R100(m, n##5) R100(m, n##6) R100(m, n##7) R100(m, n##8) R100(m, n##9)
#define R10000(m, n) R1000(m, n##0) R1000(m, n##1) R1000(m, n##2) R1000(m, n##3) R1000(m, n##4) R1000(m, n##5) R1000(m, n##6) R1000(m, n##7) R1000(m, n##8) R1000(m, n##9)
#define ALL(m) R10000(m, 1) R10000(m, 2) R10000(m, 3) R10000(m, 4) R10000(m, 5) R10000(m, 6) R1000(m, 70) R1000(m, 71) R1000(m, 72) R1000(m, 73) R1000(m, 74) R1000(m, 75)
ALL(ONE)
static function const table[] = {ALL(ADDRESS)};
static long long total() {
  long long sum = 0;
  for (function f : table) sum += f();
  return sum;
}
#ifdef CALLEE
long long callee_total() { return total(); }
function callee_function(int at) { return table[at]; }
#else
long long callee_total();
function callee_function(int at);
int main() {
  int count = int(sizeof(table) / sizeof(table[0]));
  printf("%d %lld %lld\n", count, total(), callee_total());
  printf("%d %d\n", callee_function(0) == table[0], callee_function(count - 1) == table[count - 1]);
}
#endif
