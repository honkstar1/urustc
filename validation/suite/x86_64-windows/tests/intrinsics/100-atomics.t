// The interlocked intrinsics are atomic: four threads update the same objects.
#ifndef __CPPGM__
#include <intrin.h>
#endif
int printf(const char*, ...);
void* CreateThread(void*, unsigned __int64, unsigned long (*)(void*), void*, unsigned long, unsigned long*);
unsigned long WaitForSingleObject(void*, unsigned long);

#ifdef CALLEE
static long volatile inc, add, lockValue, guarded, bits, mixed;
static __int64 volatile wide;
static short volatile narrow;
static char volatile byte;
static __declspec(align(16)) __int64 pair[2];
#ifndef __CPPGM__
__attribute__((target("cx16")))
#endif
static unsigned long run(void* argument) {
  int at = (int)(__int64)argument;
  for (int i = 0; i < 100000; ++i) {
    _InterlockedIncrement(&inc);
    _InterlockedExchangeAdd(&add, 3);
    _InterlockedIncrement64(&wide);
    _InterlockedIncrement16(&narrow);
    _InterlockedExchangeAdd8(&byte, 1);
    _InterlockedXor(&mixed, i);
    _interlockedbittestandset(&bits, at);
    _interlockedbittestandreset(&bits, at + 8);
    while (_InterlockedCompareExchange(&lockValue, 1, 0) != 0) _mm_pause();
    ++guarded;
    _ReadWriteBarrier();
    _InterlockedExchange(&lockValue, 0);
    __int64 want[2] = {pair[0], pair[1]};
    while (!_InterlockedCompareExchange128(pair, want[1] + 2, want[0] + 1, want)) {
    }
  }
  return 0;
}
#ifndef __CPPGM__
__attribute__((target("cx16")))
#endif
void calc(void) {
  void* threads[4];
  for (int i = 0; i < 4; ++i) threads[i] = CreateThread(0, 0, run, (void*)(__int64)i, 0, 0);
  for (int i = 0; i < 4; ++i) WaitForSingleObject(threads[i], 0xffffffffu);
  printf("%ld %ld %lld %d %d %ld %ld %ld %lld %lld\n", inc, add, wide, narrow, byte, mixed, bits,
         guarded, pair[0], pair[1]);
}
#else
void calc(void);
int main(void) { calc(); return 0; }
#endif
