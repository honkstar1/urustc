// AVX-512 instructions by their builtins: compares, masked moves and memory,
// conversions, gathers, scatters and masked scalar forms, over every mask byte.
typedef unsigned long long u64;
const char* kernel_name(int which);
void kernel(int which, const void* a, const void* b, const void* c, unsigned m, void* out);
#ifdef CALLEE
typedef float F16 __attribute__((vector_size(64)));
typedef float F8 __attribute__((vector_size(32)));
typedef float F4 __attribute__((vector_size(16)));
typedef double D8 __attribute__((vector_size(64)));
typedef double D4 __attribute__((vector_size(32)));
typedef double D2 __attribute__((vector_size(16)));
typedef int I16 __attribute__((vector_size(64)));
typedef int I8 __attribute__((vector_size(32)));
typedef long long Q8 __attribute__((vector_size(64)));
typedef long long Q4 __attribute__((vector_size(32)));
typedef short H16 __attribute__((vector_size(32)));
typedef unsigned char U8;
typedef unsigned short U16;
#ifdef __CPPGM__
#define FEATURES
#else
#define FEATURES __attribute__((target("avx512f,avx512dq,avx512bw,avx512vl,avx512cd,avx2,fma,f16c")))
#endif
#define IN(T, n, p) T n; __builtin_memcpy(&n, p, sizeof n)
#define OUT(v) do { auto&& v_ = (v); __builtin_memcpy(out, &v_, sizeof v_); } while (0)
// Memory that loads, stores, gathers and scatters work on.
#define BUFFER alignas(64) char buf[384]; __builtin_memcpy(buf, b, 64); __builtin_memcpy(buf + 64, c, 64); \
  __builtin_memcpy(buf + 128, a, 64); __builtin_memcpy(buf + 192, b, 64); __builtin_memcpy(buf + 256, c, 64); \
  __builtin_memcpy(buf + 320, a, 64); char* mid = buf + 160
#define INDEX32 I16 i; for (int k = 0; k < 16; k++) i[k] = (int)((((const U8*)c)[k * 4] ^ k) % 32) - 16
#define INDEX64 Q8 i; for (int k = 0; k < 8; k++) i[k] = (long long)((((const U8*)c)[k * 8] ^ k) % 32) - 16
#define KERNELS(X) \
  X(cmp_ps, IN(F16, x, a); IN(F16, y, b); U16 r[6] = {__builtin_ia32_cmpps512_mask(x, y, 0, (U16)m, 4), \
      __builtin_ia32_cmpps512_mask(x, y, 4, (U16)m, 4), __builtin_ia32_cmpps512_mask(x, y, 17, (U16)m, 4), \
      __builtin_ia32_cmpps512_mask(x, y, 18, (U16)m, 4), __builtin_ia32_cmpps512_mask(x, y, 30, (U16)m, 4), \
      __builtin_ia32_cmpps512_mask(x, y, 29, (U16)m, 4)}; OUT(r)) \
  X(cmp_pd, IN(D8, x, a); IN(D8, y, b); U8 r[3] = {__builtin_ia32_cmppd512_mask(x, y, 0, (U8)m, 4), \
      __builtin_ia32_cmppd512_mask(x, y, 4, (U8)m, 4), __builtin_ia32_cmppd512_mask(x, y, 17, (U8)m, 4)}; OUT(r)) \
  X(cmp_int, IN(I16, x, a); IN(I16, y, b); IN(Q8, p, a); IN(Q8, q, c); U16 r[4] = {__builtin_ia32_cmpd512_mask(x, y, 1, (U16)m), \
      __builtin_ia32_cmpd512_mask(x, y, 6, (U16)m), __builtin_ia32_ucmpd512_mask(x, y, 5, (U16)m), \
      __builtin_ia32_cmpq512_mask(p, q, 1, (U8)m)}; OUT(r)) \
  X(mask_ops, U16 x = (U16)m, y = (U16)(m * 0x1357 >> 3); int r[6] = {__builtin_ia32_kandhi(x, y), __builtin_ia32_korhi(x, y), \
      __builtin_ia32_kxorhi(x, y), __builtin_ia32_knothi(x), __builtin_ia32_kortestchi(x, y), __builtin_ia32_kortestzhi(x, y)}; OUT(r)) \
  X(select_ps, IN(F16, x, a); IN(F16, y, b); OUT(__builtin_ia32_selectps_512((U16)m, x, y))) \
  X(select_pd, IN(D8, x, a); IN(D8, y, b); OUT(__builtin_ia32_selectpd_512((U8)m, x, y))) \
  X(select_d, IN(I16, x, a); IN(I16, y, b); OUT(__builtin_ia32_selectd_512((U16)m, x, y))) \
  X(arithmetic, IN(F16, x, a); IN(F16, y, b); IN(F16, z, c); OUT(__builtin_elementwise_fma(x + y, x - y, z) / (y * y))) \
  X(min_max, IN(F16, x, a); IN(F16, y, b); IN(F16, z, c); OUT(__builtin_ia32_minps512(__builtin_ia32_maxps512(x, y, 4), z, 4))) \
  X(min_max_pd, IN(D8, x, a); IN(D8, y, b); IN(D8, z, c); OUT(__builtin_ia32_minpd512(__builtin_ia32_maxpd512(x, y, 4), z, 4))) \
  X(sqrt_ps, IN(F16, x, a); OUT(__builtin_ia32_sqrtps512(x * x, 4))) \
  X(sqrt_pd, IN(D8, x, a); OUT(__builtin_ia32_sqrtpd512(x * x, 4))) \
  X(rcp_ps, IN(F16, x, a); IN(F16, s, b); OUT(__builtin_ia32_rcp14ps512_mask(x, s, (U16)m))) \
  X(rcp_pd, IN(D8, x, a); IN(D8, s, b); OUT(__builtin_ia32_rcp14pd512_mask(x, s, (U8)m))) \
  X(rsqrt_ps, IN(F16, x, a); IN(F16, s, b); OUT(__builtin_ia32_rsqrt14ps512_mask(x * x, s, (U16)m))) \
  X(rsqrt_pd, IN(D8, x, a); IN(D8, s, b); OUT(__builtin_ia32_rsqrt14pd512_mask(x * x, s, (U8)m))) \
  X(integers, IN(I16, x, a); IN(I16, y, b); IN(I16, z, c); OUT((__builtin_elementwise_max(x, y) & ~z) ^ (__builtin_ia32_psrldi512(y, 7) - z))) \
  X(to_half, IN(F16, x, a); IN(H16, s, b); OUT(__builtin_ia32_vcvtps2ph512_mask(x, 4, s, (U16)m))) \
  X(to_half_down, IN(F16, x, a); IN(H16, s, b); OUT(__builtin_ia32_vcvtps2ph512_mask(x, 1, s, (U16)m))) \
  X(from_half, IN(H16, x, a); IN(F16, s, b); OUT(__builtin_ia32_vcvtph2ps512_mask(x, s, (U16)m, 4))) \
  X(to_int, IN(F16, x, a); IN(I16, s, b); OUT(__builtin_ia32_cvttps2dq512_mask(x, s, (U16)m, 4))) \
  X(to_float, IN(D8, x, a); IN(F8, s, b); OUT(__builtin_ia32_cvtpd2ps512_mask(x, s, (U8)m, 4))) \
  X(extract_pd, IN(D8, x, a); IN(D4, s, b); OUT(__builtin_ia32_extractf64x4_mask(x, 1, s, (U8)m))) \
  X(extract_ps, IN(F16, x, a); IN(F4, s, b); OUT(__builtin_ia32_extractf32x4_mask(x, 3, s, (U8)m))) \
  X(insert_pd, IN(D8, x, a); IN(D4, y, b); OUT(__builtin_ia32_insertf64x4(x, y, 1))) \
  X(loads, BUFFER; IN(F16, s, a); IN(I16, t, b); F16 u = __builtin_ia32_loadups512_mask((const float*)(mid + 4), s, (U16)m); \
      I16 v = __builtin_ia32_loaddqusi512_mask((const int*)(mid + 8), t, (U16)(m >> 1)); OUT((I16)u + v)) \
  X(stores, BUFFER; IN(F16, x, a); IN(D8, y, b); __builtin_ia32_storeups512_mask((float*)(mid + 4), x, (U16)m); \
      __builtin_ia32_storeapd512_mask((D8*)(buf + 256), y, (U8)m); U8 r[64]; for (int k = 0; k < 64; k++) r[k] = (U8)(buf[160 + k] ^ buf[200 + k] ^ buf[256 + k]); OUT(r)) \
  X(gather_ps, BUFFER; INDEX32; IN(F16, s, a); OUT(__builtin_ia32_gathersiv16sf(s, (const float*)mid, i, (U16)m, 4))) \
  X(gather_pd, BUFFER; INDEX64; IN(D8, s, a); OUT(__builtin_ia32_gatherdiv8df(s, (const double*)mid, i, (U8)m, 8))) \
  X(gather_q_ps, BUFFER; INDEX64; IN(F8, s, a); OUT(__builtin_ia32_gatherdiv16sf(s, (const float*)mid, i, (U8)m, 4))) \
  X(scatter_ps, BUFFER; INDEX32; IN(F16, x, a); __builtin_ia32_scattersiv16sf((float*)mid, (U16)m, i, x, 4); \
      U8 r[64]; for (int k = 0; k < 64; k++) r[k] = (U8)(buf[96 + k] ^ buf[160 + k]); OUT(r)) \
  X(scatter_pd, BUFFER; INDEX64; IN(D8, x, a); __builtin_ia32_scatterdiv8df((double*)mid, (U8)m, i, x, 4); \
      U8 r[64]; for (int k = 0; k < 64; k++) r[k] = (U8)(buf[96 + k] ^ buf[160 + k]); OUT(r)) \
  X(fma_ss, IN(F4, x, a); IN(F4, y, b); IN(F4, z, c); F4 r[3] = {__builtin_ia32_vfmaddss3_mask(x, y, z, (U8)m, 4), \
      __builtin_ia32_vfmaddss3_maskz(x, y, z, (U8)m, 4), __builtin_ia32_vfmaddss3_mask3(x, y, z, (U8)m, 4)}; OUT(r)) \
  X(fma_sd, IN(D2, x, a); IN(D2, y, b); IN(D2, z, c); D2 r[3] = {__builtin_ia32_vfmaddsd3_mask(x, y, z, (U8)m, 4), \
      __builtin_ia32_vfmaddsd3_maskz(x, y, z, (U8)m, 4), __builtin_ia32_vfmaddsd3_mask3(x, y, z, (U8)m, 4)}; OUT(r)) \
  X(scalar, IN(F4, x, a); IN(F4, y, b); IN(F4, s, c); F4 r[3] = {__builtin_ia32_addss_round_mask(x, y, s, (U8)m, 4), \
      __builtin_ia32_divss_round_mask(x, y, s, (U8)(m >> 1), 4), __builtin_ia32_sqrtss_round_mask(x, y * y, s, (U8)(m >> 2), 4)}; OUT(r))
#define DEFINE(name, ...) FEATURES static void k_##name(const void* a, const void* b, const void* c, unsigned m, void* out) { __VA_ARGS__; }
KERNELS(DEFINE)
typedef void (*Kernel)(const void*, const void*, const void*, unsigned, void*);
#define ENTRY(name, ...) k_##name,
static const Kernel kernels[] = {KERNELS(ENTRY)};
#define NAME(name, ...) #name,
static const char* const names[] = {KERNELS(NAME)};
const char* kernel_name(int which) { return which < (int)(sizeof names / sizeof names[0]) ? names[which] : 0; }
void kernel(int which, const void* a, const void* b, const void* c, unsigned m, void* out) { kernels[which](a, b, c, m, out); }
#else
extern "C" int printf(const char*, ...);
// AVX-512 F, DQ, CD, BW and VL, and an operating system that saves their state.
static bool avx512() {
  unsigned a = 1, b, c = 0, d;
  __asm__("cpuid" : "+a"(a), "=b"(b), "+c"(c), "=d"(d));
  if (!(c & (1u << 27))) return false;
  unsigned low, high;
  __asm__("xgetbv" : "=a"(low), "=d"(high) : "c"(0));
  if ((low & 0xe6) != 0xe6) return false;
  a = 7, c = 0;
  __asm__("cpuid" : "+a"(a), "=b"(b), "+c"(c), "=d"(d));
  const unsigned need = (1u << 16) | (1u << 17) | (1u << 28) | (1u << 30) | (1u << 31);
  return (b & need) == need;
}
static u64 state = 0x9e3779b97f4a7c15ull;
static unsigned next() {
  state ^= state << 13; state ^= state >> 7; state ^= state << 17;
  return (unsigned)state;
}
// Zeroes, infinities, denormals, small numbers and any bits but a NaN's.
static unsigned lane() {
  static const unsigned special[] = {0, 0x80000000u, 0x3f800000u, 0xbf800000u, 0x7f800000u, 0xff800000u, 1, 0x7f7fffffu};
  const unsigned pick = next() % 4;
  if (pick == 0) return special[next() % 8];
  const float small = (float)((int)(next() % 201) - 100) / 4;
  unsigned bits;
  __builtin_memcpy(&bits, &small, 4);
  if (pick == 1) return next();
  return bits;
}
int main() {
  if (!avx512()) {
    printf("no avx512\n");
    return 0;
  }
  for (int which = 0; kernel_name(which); which++) {
    u64 hash = 0;
    for (unsigned round = 0; round < 512; round++) {
      alignas(64) unsigned in[3][16];
      alignas(64) unsigned char out[192] = {};
      for (int i = 0; i < 3; i++)
        for (int k = 0; k < 16; k++) {
          unsigned v = lane();
          if ((v & 0x7fffffffu) > 0x7f800000u) v &= 0xff800000u;
          in[i][k] = v;
        }
      const unsigned mask = round < 256 ? round * 0x0101u : next();
      kernel(which, in[0], in[1], in[2], mask, out);
      for (unsigned char byte : out) hash = hash * 1099511628211ull + byte;
    }
    printf("%s %016llx\n", kernel_name(which), hash);
  }
  return 0;
}
#endif
