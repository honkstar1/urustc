// _alloca without a header (needs frames whose size varies).
#ifndef __CPPGM__
#include <intrin.h>
#include <malloc.h>
#endif
int printf(const char*, ...);
#ifdef CALLEE
volatile int size = 100;
void calc(void) {
  char* at = (char*)_alloca(size);
  at[0] = 1; at[size - 1] = 2;
  printf("%d\n", at[0] + at[99] + (int)((unsigned __int64)at & 15));
}
#else
void calc(void);
int main(void) { calc(); return 0; }
#endif
