// Microsoft's intrinsics without a header: each prints the value it computes,
// for constant and opaque operands.
#ifdef __CPPGM__
#define FEATURES
#else
#include <intrin.h>
#include <xmmintrin.h>
#define FEATURES __attribute__((target("cx16,lzcnt,popcnt,xsave")))
#endif
int printf(const char*, ...);
typedef unsigned __int64 u64;

#ifdef CALLEE
static const u64 V[] = {0, 1, 2, 3, 0x7f, 0x80, 0xff, 0x8000, 0xffff, 0x7fffffff,
    0x80000000u, 0xffffffffu, 0x123456789abcdef0ull, 0x8000000000000000ull, ~0ull};
volatile u64 opaque;
static u64 op(u64 x) { opaque = x; return opaque; }
#define N (int)(sizeof V / sizeof *V)
#define P(name, x) printf("%s %llx\n", name, (u64)(x))

FEATURES static void bits(u64 a, u64 b) {
  unsigned long index = 77;
  unsigned char found = _BitScanForward(&index, (unsigned long)a);
  P("bsf", found); P("", index);
  index = 77; found = _BitScanReverse(&index, (unsigned long)a); P("bsr", found); P("", index);
  index = 77; found = _BitScanForward64(&index, a); P("bsf64", found); P("", index);
  index = 77; found = _BitScanReverse64(&index, a); P("bsr64", found); P("", index);
  P("popcnt16", __popcnt16((unsigned short)a)); P("popcnt", __popcnt((unsigned)a)); P("popcnt64", __popcnt64(a));
  P("lzcnt16", __lzcnt16((unsigned short)a)); P("lzcnt", __lzcnt((unsigned)a)); P("lzcnt64", __lzcnt64(a));
  P("bswap16", _byteswap_ushort((unsigned short)a)); P("bswap32", _byteswap_ulong((unsigned long)a));
  P("bswap64", _byteswap_uint64(a));
  P("rotl8", _rotl8((unsigned char)a, (unsigned char)b)); P("rotr8", _rotr8((unsigned char)a, (unsigned char)b));
  P("rotl16", _rotl16((unsigned short)a, (unsigned char)b)); P("rotr16", _rotr16((unsigned short)a, (unsigned char)b));
  P("rotl", _rotl((unsigned)a, (int)b)); P("rotr", _rotr((unsigned)a, (int)b));
  P("lrotl", _lrotl((unsigned long)a, (int)b)); P("lrotr", _lrotr((unsigned long)a, (int)b));
  P("rotl64", _rotl64(a, (int)b)); P("rotr64", _rotr64(a, (int)b));
  u64 high = 0;
  P("umul128", _umul128(a, b, &high)); P("", high);
  long long shigh = 0;
  P("mul128", _mul128(a, b, &shigh)); P("", shigh);
  P("umulh", __umulh(a, b)); P("mulh", __mulh(a, b));
  P("emul", __emul((int)a, (int)b)); P("emulu", __emulu((unsigned)a, (unsigned)b));
  P("shl128", __shiftleft128(a, b, (unsigned char)(b & 63))); P("shr128", __shiftright128(a, b, (unsigned char)(b & 63)));
}

FEATURES static void memory(u64 a, u64 b) {
  long w = (long)a; long long q = (long long)a;
  int at = (int)(b & 31);
  P("bt", _bittest(&w, at)); P("btc", _bittestandcomplement(&w, at)); P("", w);
  P("btr", _bittestandreset(&w, at)); P("", w); P("bts", _bittestandset(&w, at)); P("", w);
  P("bt64", _bittest64(&q, b & 63)); P("btc64", _bittestandcomplement64(&q, b & 63)); P("", q);
  P("ibtr", _interlockedbittestandreset(&w, at)); P("", w); P("ibts", _interlockedbittestandset(&w, at)); P("", w);
  P("ibtr64", _interlockedbittestandreset64(&q, b & 63)); P("", q);
  P("ibts64", _interlockedbittestandset64(&q, b & 63)); P("", q);
#define LOCKED(T, S) { T x = (T)a; T y = (T)b; \
  P("and" #S, _InterlockedAnd##S(&x, y)); P("", x); P("or" #S, _InterlockedOr##S(&x, y)); P("", x); \
  P("xor" #S, _InterlockedXor##S(&x, y)); P("", x); P("xchg" #S, _InterlockedExchange##S(&x, y)); P("", x); \
  P("add" #S, _InterlockedExchangeAdd##S(&x, y)); P("", x); \
  P("cas" #S, _InterlockedCompareExchange##S(&x, 5, x)); P("", x); \
  P("nocas" #S, _InterlockedCompareExchange##S(&x, 6, (T)(x + 1))); P("", x); }
#define STEPPED(T, S) { T x = (T)a; P("inc" #S, _InterlockedIncrement##S(&x)); P("", x); \
  P("dec" #S, _InterlockedDecrement##S(&x)); P("dec" #S, _InterlockedDecrement##S(&x)); P("", x); }
  LOCKED(char, 8) LOCKED(short, 16) LOCKED(long, ) LOCKED(long long, 64)
  STEPPED(short, 16) STEPPED(long, ) STEPPED(long long, 64)
  { void* p = (void*)a; P("casp", _InterlockedCompareExchangePointer(&p, (void*)b, (void*)a)); P("", p);
    P("xchgp", _InterlockedExchangePointer(&p, (void*)a)); P("", p); }
  { __declspec(align(16)) long long pair[2]; long long want[2];
    pair[0] = a; pair[1] = b; want[0] = a; want[1] = b;
    P("cas128", _InterlockedCompareExchange128(pair, (long long)(b + 1), (long long)(a + 1), want));
    P("", pair[0]); P("", pair[1]); P("", want[0]); P("", want[1]);
    P("cas128", _InterlockedCompareExchange128(pair, 3, 4, want));
    P("", pair[0]); P("", pair[1]); P("", want[0]); P("", want[1]); }
  { char c; short s; int i; long long l;
    __iso_volatile_store8(&c, (char)a); __iso_volatile_store16(&s, (short)a);
    __iso_volatile_store32(&i, (int)a); __iso_volatile_store64(&l, (long long)a);
    P("iso8", __iso_volatile_load8(&c)); P("iso16", __iso_volatile_load16(&s));
    P("iso32", __iso_volatile_load32(&i)); P("iso64", __iso_volatile_load64(&l)); }
}

__declspec(noinline) static void* where(void) { return _ReturnAddress(); }
__declspec(noinline) static int slot(void) {
  void** a = (void**)_AddressOfReturnAddress();
  return *a == _ReturnAddress();
}

FEATURES void calc(void) {
  for (int i = 0; i < N; ++i)
    for (int j = 0; j < N; ++j) { bits(op(V[i]), op(V[j])); memory(op(V[i]), op(V[j])); }
  bits(0x123456789abcdef0ull, 13);
  memory(0xfedcba9876543210ull, 77);
  unsigned char bytes[40] = {0};
  __stosb(bytes + 1, 0xab, 37);
  unsigned char copy[40] = {0};
  __movsb(copy + 2, bytes, 38);
  for (int i = 0; i < 40; ++i) printf("%02x%02x ", bytes[i], copy[i]);
  int leaf[4], sub[4];
  __cpuid(leaf, 0); __cpuidex(sub, 0, 0);
  P("cpuid", leaf[0] == sub[0] && leaf[1] == sub[1] && leaf[1] != 0);
  P("readgs", __readgsqword(0x30) != 0); P("self", *(u64*)(__readgsqword(0x30) + 0x30) == __readgsqword(0x30));
  P("gsdword", __readgsdword(0x40) != 0);
  P("rdtsc", __rdtsc() < __rdtsc());
  P("xgetbv", _xgetbv(0) & 3);
  P("retaddr", where() != 0); P("retslot", slot());
  static char line[64];
  _mm_prefetch(line, 0); _mm_prefetch(line, 1); _mm_prefetch(line, 2); _mm_prefetch(line, 3);
  _mm_pause(); _mm_mfence(); _mm_lfence(); _mm_sfence(); __faststorefence();
  _ReadWriteBarrier(); _ReadBarrier(); _WriteBarrier(); __nop();
  unsigned csr = _mm_getcsr(); _mm_setcsr(csr | 0x8000); P("csr", _mm_getcsr() == (csr | 0x8000)); _mm_setcsr(csr);
  int evaluated = 0; __noop(evaluated++); P("noop", evaluated);
  if (op(0)) { __debugbreak(); __fastfail(3); }
  __assume(opaque < 100);
}
#else
void calc(void);
int main(void) { calc(); return 0; }
#endif
