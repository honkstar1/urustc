// Results of 256-bit and 512-bit vectors in ymm0 and zmm0, where the function
// has the registers. Arguments go by address.
typedef float F8 __attribute__((vector_size(32)));
typedef int I16 __attribute__((vector_size(64)));
#define AVX __attribute__((target("avx2")))
#define AVX512 __attribute__((target("avx512f")))
struct Source {
  int bias;
  AVX F8 get(F8 a);
};
typedef F8 (*F8Function)(F8, F8);
AVX F8 avx8(F8 a, F8 b);
AVX512 I16 wide16(I16 a, I16 b);
AVX F8 avx_calls(F8Function f, F8 (Source::*m)(F8), F8 a);
#ifdef CALLEE
AVX F8 avx8(F8 a, F8 b) { return a - b; }
AVX512 I16 wide16(I16 a, I16 b) { return a ^ b; }
F8 Source::get(F8 a) { return a + (float)bias; }
AVX F8 avx_calls(F8Function f, F8 (Source::*m)(F8), F8 a) {
  Source s = {3};
  return (s.*m)(f(a, a + a));
}
#else
extern "C" int printf(const char*, ...);
template <class V> static void show(const char* name, const V& v) {
  unsigned hash = 0;
  const unsigned char* bytes = (const unsigned char*)&v;
  for (unsigned i = 0; i < sizeof v; i++) hash = hash * 31 + bytes[i];
  printf("%s %08x\n", name, hash);
}
// AVX2 and AVX-512F, and an operating system that saves their state.
static bool avx512() {
  unsigned a = 1, b, c = 0, d;
  __asm__("cpuid" : "+a"(a), "=b"(b), "+c"(c), "=d"(d));
  if (!(c & (1u << 27))) return false;
  unsigned low, high;
  __asm__("xgetbv" : "=a"(low), "=d"(high) : "c"(0));
  if ((low & 0xe6) != 0xe6) return false;
  a = 7, c = 0;
  __asm__("cpuid" : "+a"(a), "=b"(b), "+c"(c), "=d"(d));
  return (b & ((1u << 5) | (1u << 16))) == ((1u << 5) | (1u << 16));
}
AVX static void with_avx() {
  F8 a = {1, 2, 3, 4, 5, 6, 7, 8}, b = {8, 7, 6, 5, 4, 3, 2, 100};
  show("avx8", avx8(a, b));
  F8Function f = avx8;
  show("avx pointer", f(b, a));
  Source s = {5};
  show("member", s.get(a));
  show("through", avx_calls(avx8, &Source::get, a));
}
AVX512 static void with_avx512() {
  I16 i = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16};
  show("wide16", wide16(i, i + i));
}
int main() {
  if (!avx512()) {
    printf("no avx512\n");
    return 0;
  }
  with_avx();
  with_avx512();
  return 0;
}
#endif
