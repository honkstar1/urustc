// __va_start, which the Microsoft headers declare and va_start calls on x64.
#ifdef CALLEE
extern "C" void __cdecl __va_start(char**, ...);

extern "C" int sum(int count, ...) {
  char* list;
  __va_start(&list, count);
  int total = 0;
  for (int i = 0; i < count; ++i) total += __builtin_va_arg(list, int);
  __builtin_va_end(list);
  return total;
}

extern "C" long long mixed(double first, const char* kinds, ...) {
  char* list;
  __va_start(&list, kinds);
  long long total = (long long)first;
  for (; *kinds; ++kinds)
    if (*kinds == 'd') total = total * 10 + (long long)__builtin_va_arg(list, double);
    else total = total * 10 + __builtin_va_arg(list, long long);
  __builtin_va_end(list);
  return total;
}
#else
extern "C" int printf(const char*, ...);
extern "C" int sum(int, ...);
extern "C" long long mixed(double, const char*, ...);

int main() {
  printf("%d %d\n", sum(0), sum(6, 1, 2, 3, 4, 5, 6));
  printf("%lld\n", mixed(1.0, "dldld", 2.0, 3LL, 4.0, 5LL, 6.0));
}
#endif
