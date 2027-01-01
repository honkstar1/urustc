// The intrinsics lowered to LowIR operations: byte swaps, rotates (constant, variable, and the portable masked shifts), bit scans, population counts, interlocked add/exchange/compare.
extern "C" int printf(char const*, ...);
extern "C" {
unsigned short _byteswap_ushort(unsigned short);
unsigned long _byteswap_ulong(unsigned long);
unsigned __int64 _byteswap_uint64(unsigned __int64);
unsigned int _rotl(unsigned int, int);
unsigned int _rotr(unsigned int, int);
unsigned long _lrotl(unsigned long, int);
unsigned __int64 _rotl64(unsigned __int64, int);
unsigned __int64 _rotr64(unsigned __int64, int);
unsigned char _BitScanForward(unsigned long*, unsigned long);
unsigned char _BitScanReverse(unsigned long*, unsigned long);
unsigned char _BitScanForward64(unsigned long*, unsigned __int64);
unsigned char _BitScanReverse64(unsigned long*, unsigned __int64);
unsigned int __popcnt(unsigned int);
unsigned __int64 __popcnt64(unsigned __int64);
short _InterlockedIncrement16(short volatile*);
long _InterlockedIncrement(long volatile*);
__int64 _InterlockedDecrement64(__int64 volatile*);
char _InterlockedExchangeAdd8(char volatile*, char);
long _InterlockedExchangeAdd(long volatile*, long);
__int64 _InterlockedExchangeSub64(__int64 volatile*, __int64);
short _InterlockedExchange16(short volatile*, short);
void* _InterlockedExchangePointer(void* volatile*, void*);
long _InterlockedCompareExchange(long volatile*, long, long);
__int64 _InterlockedCompareExchange64(__int64 volatile*, __int64, __int64);
char _InterlockedCompareExchange8(char volatile*, char, char);
void run(unsigned __int64 value, int count);
}
#ifdef CALLEE
unsigned m32(unsigned x, int n) { return x << (n & 31) | x >> (-n & 31); }
unsigned r32(unsigned x, int n) { return x >> (n & 31) | x << (-n & 31); }
unsigned __int64 m64(unsigned __int64 x, int n) { return x << (n & 63) | x >> (-n & 63); }
unsigned __int64 r64(unsigned __int64 x, int n) { return x >> (n & 63) | x << (-n & 63); }
extern "C" void run(unsigned __int64 value, int count) {
  unsigned low = unsigned(value);
  printf("swap %x %lx %llx\n", _byteswap_ushort((unsigned short)value), _byteswap_ulong(low), _byteswap_uint64(value));
  printf("rot %x %x %lx %llx %llx\n", _rotl(low, count), _rotr(low, count), _lrotl(low, count),
         _rotl64(value, count), _rotr64(value, count));
  printf("fixed %x %x %llx\n", _rotl(low, 5), _rotr(low, 30), _rotl64(value, 45));
  printf("masked %x %x %llx %llx\n", m32(low, count), r32(low, count), m64(value, count), r64(value, count));
  unsigned long a = 77, b = 77, c = 77, d = 77, e = 77;
  int f = _BitScanForward(&a, low), r = _BitScanReverse(&b, low);
  int f64 = _BitScanForward64(&c, value), r64_ = _BitScanReverse64(&d, value);
  int none = _BitScanForward(&e, (unsigned long)(count - count));
  printf("scan %d %lu %d %lu %d %lu %d %lu %d %lu\n", f, a, r, b, f64, c, r64_, d, none, e);
  printf("count %u %llu\n", __popcnt(low), __popcnt64(value));
  short volatile s = (short)value;
  long volatile l = (long)value;
  __int64 volatile q = (__int64)value;
  char volatile byte = (char)value;
  void* volatile pointer = (void*)&a;
  int i16 = _InterlockedIncrement16(&s);
  long i32 = _InterlockedIncrement(&l);
  __int64 i64 = _InterlockedDecrement64(&q);
  printf("step %d %ld %lld %d %ld %lld\n", i16, i32, i64, s, l, q);
  int o8 = _InterlockedExchangeAdd8(&byte, (char)count);
  long o32 = _InterlockedExchangeAdd(&l, count);
  __int64 o64 = _InterlockedExchangeSub64(&q, value);
  _InterlockedExchangeAdd(&l, 2);
  printf("add %d %ld %lld %d %ld %lld\n", o8, o32, o64, byte, l, q);
  int x16 = _InterlockedExchange16(&s, 7);
  int same = _InterlockedExchangePointer(&pointer, (void*)&b) == (void*)&a;
  printf("exchange %d %d %d %d\n", x16, s, same, pointer == (void*)&b);
  long hit = _InterlockedCompareExchange(&l, 5, l);
  long miss = _InterlockedCompareExchange(&l, 9, hit + 100);
  __int64 hit64 = _InterlockedCompareExchange64(&q, -3, q);
  char miss8 = _InterlockedCompareExchange8(&byte, 1, (char)(byte + 1));
  printf("compare %ld %ld %ld %lld %lld %d %d\n", hit, miss, l, hit64, q, miss8, byte);
}
#else
int main() {
  int counts[] = {0, 1, 7, 31, 32, 63, 64, -5};
  for (int n : counts) run(0x8123456789abcd40ull + n, n);
  run(0, 3);
  run(0x100000000ull, 13);
  return 0;
}
#endif
