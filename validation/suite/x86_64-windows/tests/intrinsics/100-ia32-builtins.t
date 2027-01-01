// The __builtin_ia32_ functions a process can run here, by value.
#ifdef CALLEE
int printf(const char*, ...);
int fflush(void*);
typedef char VA __attribute__((__vector_size__(16)));
typedef char VB __attribute__((__vector_size__(32)));
typedef unsigned char VC __attribute__((__vector_size__(32)));
typedef short VH __attribute__((__vector_size__(16)));
typedef short VI __attribute__((__vector_size__(32)));
typedef unsigned short VJ __attribute__((__vector_size__(32)));
typedef int VW __attribute__((__vector_size__(16)));
typedef int VX __attribute__((__vector_size__(32)));
typedef long long VR __attribute__((__vector_size__(16)));
typedef long long VS __attribute__((__vector_size__(32)));
typedef float VF __attribute__((__vector_size__(16)));
typedef float VG __attribute__((__vector_size__(32)));
typedef double VD __attribute__((__vector_size__(16)));
typedef double VE __attribute__((__vector_size__(32)));
#ifdef __CPPGM__
#define FEATURES
#else
#define FEATURES __attribute__((target("avx2,fma,f16c,aes,vaes,pclmul,vpclmulqdq,sha,gfni,bmi,bmi2,sse4.2,crc32,xsave,xsaveopt,xsavec,xsaves,fxsr,fsgsbase,rdrnd,rdseed,rdpid,clflushopt,clwb,rtm,serialize,waitpkg,mwaitx,invpcid")))
#endif
__declspec(align(64)) static unsigned char M[4096];
volatile unsigned long long seed = 1;
static void fill(void* at, int n, int k, char kind) {
  unsigned char* p = (unsigned char*)at;
  if (kind == 'f') for (int i = 0; i < n / 4; ++i) ((float*)p)[i] = (float)((i * 7 + k * 3) % 11) * 1.25f - 3.0f * (float)seed;
  else if (kind == 'd') for (int i = 0; i < n / 8; ++i) ((double*)p)[i] = (double)((i * 5 + k * 3) % 7) * 1.5 - 2.0 * (double)seed;
  else if (kind == 'x') for (int i = 0; i < n / 4; ++i) ((int*)p)[i] = (i * 3 + k) % 8;
  else if (kind == 'y') for (int i = 0; i < n / 8; ++i) ((long long*)p)[i] = (i * 3 + k) % 8;
  else for (int i = 0; i < n; ++i) p[i] = (unsigned char)(i * 37 + k * 101 + (i & 1 ? 200 : 3) + seed);
}
static void show(const char* name, const void* at, int n) {
  const unsigned char* p = (const unsigned char*)at;
  printf("%s ", name);
  for (int i = 0; i < n; ++i) printf("%02x", p[i]);
  printf("\n");
  fflush(0);
}
FEATURES static void t_addsubpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_addsubpd256(a0, a1);
  show("addsubpd256", &result, sizeof result);
}
FEATURES static void t_addsubps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_addsubps256(a0, a1);
  show("addsubps256", &result, sizeof result);
}
FEATURES static void t_aesdec128(void) {
  fill(M, 4096, 2, 0);
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VR result = __builtin_ia32_aesdec128(a0, a1);
  show("aesdec128", &result, sizeof result);
}
FEATURES static void t_aesdec256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_aesdec256(a0, a1);
  show("aesdec256", &result, sizeof result);
}
FEATURES static void t_aesdeclast128(void) {
  fill(M, 4096, 2, 0);
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VR result = __builtin_ia32_aesdeclast128(a0, a1);
  show("aesdeclast128", &result, sizeof result);
}
FEATURES static void t_aesdeclast256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_aesdeclast256(a0, a1);
  show("aesdeclast256", &result, sizeof result);
}
FEATURES static void t_aesenc128(void) {
  fill(M, 4096, 2, 0);
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VR result = __builtin_ia32_aesenc128(a0, a1);
  show("aesenc128", &result, sizeof result);
}
FEATURES static void t_aesenc256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_aesenc256(a0, a1);
  show("aesenc256", &result, sizeof result);
}
FEATURES static void t_aesenclast128(void) {
  fill(M, 4096, 2, 0);
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VR result = __builtin_ia32_aesenclast128(a0, a1);
  show("aesenclast128", &result, sizeof result);
}
FEATURES static void t_aesenclast256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_aesenclast256(a0, a1);
  show("aesenclast256", &result, sizeof result);
}
FEATURES static void t_aesimc128(void) {
  fill(M, 4096, 2, 0);
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VR result = __builtin_ia32_aesimc128(a0);
  show("aesimc128", &result, sizeof result);
}
FEATURES static void t_aeskeygenassist128(void) {
  fill(M, 4096, 2, 0);
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VR result = __builtin_ia32_aeskeygenassist128(a0, 1);
  show("aeskeygenassist128", &result, sizeof result);
}
FEATURES static void t_bextr_u32(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned int a0 = (unsigned int)(0x12345678abcdef);
  volatile unsigned int a1 = (unsigned int)(5);
  unsigned int result = __builtin_ia32_bextr_u32(a0, a1);
  show("bextr_u32", &result, sizeof result);
}
FEATURES static void t_bextr_u64(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a0 = (unsigned long long)(0x12345678abcdef);
  volatile unsigned long long a1 = (unsigned long long)(5);
  unsigned long long result = __builtin_ia32_bextr_u64(a0, a1);
  show("bextr_u64", &result, sizeof result);
}
FEATURES static void t_blendpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_blendpd256(a0, a1, 1);
  show("blendpd256", &result, sizeof result);
}
FEATURES static void t_blendps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_blendps256(a0, a1, 1);
  show("blendps256", &result, sizeof result);
}
FEATURES static void t_blendvpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE a2; fill(&a2, sizeof a2, 3, 'd');
  VE result = __builtin_ia32_blendvpd256(a0, a1, a2);
  show("blendvpd256", &result, sizeof result);
}
FEATURES static void t_blendvps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG a2; fill(&a2, sizeof a2, 3, 'f');
  VG result = __builtin_ia32_blendvps256(a0, a1, a2);
  show("blendvps256", &result, sizeof result);
}
FEATURES static void t_bzhi_di(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a0 = (unsigned long long)(0x12345678abcdef);
  volatile unsigned long long a1 = (unsigned long long)(5);
  unsigned long long result = __builtin_ia32_bzhi_di(a0, a1);
  show("bzhi_di", &result, sizeof result);
}
FEATURES static void t_bzhi_si(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned int a0 = (unsigned int)(0x12345678abcdef);
  volatile unsigned int a1 = (unsigned int)(5);
  unsigned int result = __builtin_ia32_bzhi_si(a0, a1);
  show("bzhi_si", &result, sizeof result);
}
FEATURES static void t_clflushopt(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_clflushopt((void*)M);
  show("clflushopt", M, 128);
}
FEATURES static void t_clwb(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_clwb((void*)M);
  show("clwb", M, 128);
}
FEATURES static void t_cmppd(void) {
  fill(M, 4096, 2, 'd');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VD a1; fill(&a1, sizeof a1, 2, 'd');
  VD result = __builtin_ia32_cmppd(a0, a1, 1);
  show("cmppd", &result, sizeof result);
}
FEATURES static void t_cmppd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_cmppd256(a0, a1, 1);
  show("cmppd256", &result, sizeof result);
}
FEATURES static void t_cmpps(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VF a1; fill(&a1, sizeof a1, 2, 'f');
  VF result = __builtin_ia32_cmpps(a0, a1, 1);
  show("cmpps", &result, sizeof result);
}
FEATURES static void t_cmpps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_cmpps256(a0, a1, 1);
  show("cmpps256", &result, sizeof result);
}
FEATURES static void t_cmpsd(void) {
  fill(M, 4096, 2, 'f');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VD a1; fill(&a1, sizeof a1, 2, 'd');
  VD result = __builtin_ia32_cmpsd(a0, a1, 1);
  show("cmpsd", &result, sizeof result);
}
FEATURES static void t_cmpss(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VF a1; fill(&a1, sizeof a1, 2, 'f');
  VF result = __builtin_ia32_cmpss(a0, a1, 1);
  show("cmpss", &result, sizeof result);
}
FEATURES static void t_crc32di(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a0 = (unsigned long long)(0x12345678abcdef);
  volatile unsigned long long a1 = (unsigned long long)(5);
  unsigned long long result = __builtin_ia32_crc32di(a0, a1);
  show("crc32di", &result, sizeof result);
}
FEATURES static void t_crc32hi(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned int a0 = (unsigned int)(0x12345678abcdef);
  volatile unsigned short a1 = (unsigned short)(5);
  unsigned int result = __builtin_ia32_crc32hi(a0, a1);
  show("crc32hi", &result, sizeof result);
}
FEATURES static void t_crc32qi(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned int a0 = (unsigned int)(0x12345678abcdef);
  volatile unsigned char a1 = (unsigned char)(5);
  unsigned int result = __builtin_ia32_crc32qi(a0, a1);
  show("crc32qi", &result, sizeof result);
}
FEATURES static void t_crc32si(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned int a0 = (unsigned int)(0x12345678abcdef);
  volatile unsigned int a1 = (unsigned int)(5);
  unsigned int result = __builtin_ia32_crc32si(a0, a1);
  show("crc32si", &result, sizeof result);
}
FEATURES static void t_cvtpd2dq256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VW result = __builtin_ia32_cvtpd2dq256(a0);
  show("cvtpd2dq256", &result, sizeof result);
}
FEATURES static void t_cvtpd2ps256(void) {
  fill(M, 4096, 2, 'f');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VF result = __builtin_ia32_cvtpd2ps256(a0);
  show("cvtpd2ps256", &result, sizeof result);
}
FEATURES static void t_cvtps2dq256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VX result = __builtin_ia32_cvtps2dq256(a0);
  show("cvtps2dq256", &result, sizeof result);
}
FEATURES static void t_cvttpd2dq256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VW result = __builtin_ia32_cvttpd2dq256(a0);
  show("cvttpd2dq256", &result, sizeof result);
}
FEATURES static void t_cvttps2dq256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VX result = __builtin_ia32_cvttps2dq256(a0);
  show("cvttps2dq256", &result, sizeof result);
}
FEATURES static void t_dpps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_dpps256(a0, a1, 1);
  show("dpps256", &result, sizeof result);
}
FEATURES static void t_emms(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_emms();
  show("emms", M, 128);
}
FEATURES static void t_extract128i256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VR result = __builtin_ia32_extract128i256(a0, 1);
  show("extract128i256", &result, sizeof result);
}
FEATURES static void t_fxsave(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_fxsave((void*)M);
}
FEATURES static void t_fxsave64(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_fxsave64((void*)M);
}
FEATURES static void t_gatherd_d(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a2; fill(&a2, sizeof a2, 3, 'x');
  VW a3; fill(&a3, sizeof a3, 4, 0);
  VW result = __builtin_ia32_gatherd_d(a0, (void*)M, a2, a3, 4);
  show("gatherd_d", &result, sizeof result);
}
FEATURES static void t_gatherd_d256(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a2; fill(&a2, sizeof a2, 3, 'x');
  VX a3; fill(&a3, sizeof a3, 4, 0);
  VX result = __builtin_ia32_gatherd_d256(a0, (void*)M, a2, a3, 4);
  show("gatherd_d256", &result, sizeof result);
}
FEATURES static void t_gatherd_pd(void) {
  fill(M, 4096, 2, 'd');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VW a2; fill(&a2, sizeof a2, 3, 'x');
  VD a3; fill(&a3, sizeof a3, 4, 'd');
  VD result = __builtin_ia32_gatherd_pd(a0, (void*)M, a2, a3, 8);
  show("gatherd_pd", &result, sizeof result);
}
FEATURES static void t_gatherd_pd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VW a2; fill(&a2, sizeof a2, 3, 'x');
  VE a3; fill(&a3, sizeof a3, 4, 'd');
  VE result = __builtin_ia32_gatherd_pd256(a0, (void*)M, a2, a3, 8);
  show("gatherd_pd256", &result, sizeof result);
}
FEATURES static void t_gatherd_ps(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VW a2; fill(&a2, sizeof a2, 3, 'x');
  VF a3; fill(&a3, sizeof a3, 4, 'f');
  VF result = __builtin_ia32_gatherd_ps(a0, (void*)M, a2, a3, 4);
  show("gatherd_ps", &result, sizeof result);
}
FEATURES static void t_gatherd_ps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VX a2; fill(&a2, sizeof a2, 3, 'x');
  VG a3; fill(&a3, sizeof a3, 4, 'f');
  VG result = __builtin_ia32_gatherd_ps256(a0, (void*)M, a2, a3, 4);
  show("gatherd_ps256", &result, sizeof result);
}
FEATURES static void t_gatherd_q(void) {
  fill(M, 4096, 2, 0);
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VW a2; fill(&a2, sizeof a2, 3, 'x');
  VR a3; fill(&a3, sizeof a3, 4, 0);
  VR result = __builtin_ia32_gatherd_q(a0, (void*)M, a2, a3, 8);
  show("gatherd_q", &result, sizeof result);
}
FEATURES static void t_gatherd_q256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VW a2; fill(&a2, sizeof a2, 3, 'x');
  VS a3; fill(&a3, sizeof a3, 4, 0);
  VS result = __builtin_ia32_gatherd_q256(a0, (void*)M, a2, a3, 8);
  show("gatherd_q256", &result, sizeof result);
}
FEATURES static void t_gatherq_d(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VR a2; fill(&a2, sizeof a2, 3, 'y');
  VW a3; fill(&a3, sizeof a3, 4, 0);
  VW result = __builtin_ia32_gatherq_d(a0, (void*)M, a2, a3, 4);
  show("gatherq_d", &result, sizeof result);
}
FEATURES static void t_gatherq_d256(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VS a2; fill(&a2, sizeof a2, 3, 'y');
  VW a3; fill(&a3, sizeof a3, 4, 0);
  VW result = __builtin_ia32_gatherq_d256(a0, (void*)M, a2, a3, 4);
  show("gatherq_d256", &result, sizeof result);
}
FEATURES static void t_gatherq_pd(void) {
  fill(M, 4096, 2, 'd');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VR a2; fill(&a2, sizeof a2, 3, 'y');
  VD a3; fill(&a3, sizeof a3, 4, 'd');
  VD result = __builtin_ia32_gatherq_pd(a0, (void*)M, a2, a3, 8);
  show("gatherq_pd", &result, sizeof result);
}
FEATURES static void t_gatherq_pd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VS a2; fill(&a2, sizeof a2, 3, 'y');
  VE a3; fill(&a3, sizeof a3, 4, 'd');
  VE result = __builtin_ia32_gatherq_pd256(a0, (void*)M, a2, a3, 8);
  show("gatherq_pd256", &result, sizeof result);
}
FEATURES static void t_gatherq_ps(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VR a2; fill(&a2, sizeof a2, 3, 'y');
  VF a3; fill(&a3, sizeof a3, 4, 'f');
  VF result = __builtin_ia32_gatherq_ps(a0, (void*)M, a2, a3, 4);
  show("gatherq_ps", &result, sizeof result);
}
FEATURES static void t_gatherq_ps256(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VS a2; fill(&a2, sizeof a2, 3, 'y');
  VF a3; fill(&a3, sizeof a3, 4, 'f');
  VF result = __builtin_ia32_gatherq_ps256(a0, (void*)M, a2, a3, 4);
  show("gatherq_ps256", &result, sizeof result);
}
FEATURES static void t_gatherq_q(void) {
  fill(M, 4096, 2, 0);
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VR a2; fill(&a2, sizeof a2, 3, 'y');
  VR a3; fill(&a3, sizeof a3, 4, 0);
  VR result = __builtin_ia32_gatherq_q(a0, (void*)M, a2, a3, 8);
  show("gatherq_q", &result, sizeof result);
}
FEATURES static void t_gatherq_q256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a2; fill(&a2, sizeof a2, 3, 'y');
  VS a3; fill(&a3, sizeof a3, 4, 0);
  VS result = __builtin_ia32_gatherq_q256(a0, (void*)M, a2, a3, 8);
  show("gatherq_q256", &result, sizeof result);
}
FEATURES static void t_haddpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_haddpd256(a0, a1);
  show("haddpd256", &result, sizeof result);
}
FEATURES static void t_haddps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_haddps256(a0, a1);
  show("haddps256", &result, sizeof result);
}
FEATURES static void t_hsubpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_hsubpd256(a0, a1);
  show("hsubpd256", &result, sizeof result);
}
FEATURES static void t_hsubps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_hsubps256(a0, a1);
  show("hsubps256", &result, sizeof result);
}
FEATURES static void t_lddqu256(void) {
  fill(M, 4096, 2, 0);
  VB result = __builtin_ia32_lddqu256((void*)M);
  show("lddqu256", &result, sizeof result);
}
FEATURES static void t_maskloadd(void) {
  fill(M, 4096, 2, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_maskloadd((void*)M, a1);
  show("maskloadd", &result, sizeof result);
}
FEATURES static void t_maskloadd256(void) {
  fill(M, 4096, 2, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_maskloadd256((void*)M, a1);
  show("maskloadd256", &result, sizeof result);
}
FEATURES static void t_maskloadpd(void) {
  fill(M, 4096, 2, 'd');
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VD result = __builtin_ia32_maskloadpd((void*)M, a1);
  show("maskloadpd", &result, sizeof result);
}
FEATURES static void t_maskloadpd256(void) {
  fill(M, 4096, 2, 'd');
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VE result = __builtin_ia32_maskloadpd256((void*)M, a1);
  show("maskloadpd256", &result, sizeof result);
}
FEATURES static void t_maskloadps(void) {
  fill(M, 4096, 2, 'f');
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VF result = __builtin_ia32_maskloadps((void*)M, a1);
  show("maskloadps", &result, sizeof result);
}
FEATURES static void t_maskloadps256(void) {
  fill(M, 4096, 2, 'f');
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VG result = __builtin_ia32_maskloadps256((void*)M, a1);
  show("maskloadps256", &result, sizeof result);
}
FEATURES static void t_maskloadq(void) {
  fill(M, 4096, 2, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VR result = __builtin_ia32_maskloadq((void*)M, a1);
  show("maskloadq", &result, sizeof result);
}
FEATURES static void t_maskloadq256(void) {
  fill(M, 4096, 2, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_maskloadq256((void*)M, a1);
  show("maskloadq256", &result, sizeof result);
}
FEATURES static void t_maskmovdqu(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  __builtin_ia32_maskmovdqu(a0, a1, (void*)M);
  show("maskmovdqu", M, 128);
}
FEATURES static void t_maskstored(void) {
  fill(M, 4096, 2, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW a2; fill(&a2, sizeof a2, 3, 0);
  __builtin_ia32_maskstored((void*)M, a1, a2);
  show("maskstored", M, 128);
}
FEATURES static void t_maskstored256(void) {
  fill(M, 4096, 2, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX a2; fill(&a2, sizeof a2, 3, 0);
  __builtin_ia32_maskstored256((void*)M, a1, a2);
  show("maskstored256", M, 128);
}
FEATURES static void t_maskstorepd(void) {
  fill(M, 4096, 2, 'd');
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VD a2; fill(&a2, sizeof a2, 3, 'd');
  __builtin_ia32_maskstorepd((void*)M, a1, a2);
  show("maskstorepd", M, 128);
}
FEATURES static void t_maskstorepd256(void) {
  fill(M, 4096, 2, 'd');
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VE a2; fill(&a2, sizeof a2, 3, 'd');
  __builtin_ia32_maskstorepd256((void*)M, a1, a2);
  show("maskstorepd256", M, 128);
}
FEATURES static void t_maskstoreps(void) {
  fill(M, 4096, 2, 'f');
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VF a2; fill(&a2, sizeof a2, 3, 'f');
  __builtin_ia32_maskstoreps((void*)M, a1, a2);
  show("maskstoreps", M, 128);
}
FEATURES static void t_maskstoreps256(void) {
  fill(M, 4096, 2, 'f');
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VG a2; fill(&a2, sizeof a2, 3, 'f');
  __builtin_ia32_maskstoreps256((void*)M, a1, a2);
  show("maskstoreps256", M, 128);
}
FEATURES static void t_maskstoreq(void) {
  fill(M, 4096, 2, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VR a2; fill(&a2, sizeof a2, 3, 0);
  __builtin_ia32_maskstoreq((void*)M, a1, a2);
  show("maskstoreq", M, 128);
}
FEATURES static void t_maskstoreq256(void) {
  fill(M, 4096, 2, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VS a2; fill(&a2, sizeof a2, 3, 0);
  __builtin_ia32_maskstoreq256((void*)M, a1, a2);
  show("maskstoreq256", M, 128);
}
FEATURES static void t_maxpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_maxpd256(a0, a1);
  show("maxpd256", &result, sizeof result);
}
FEATURES static void t_maxps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_maxps256(a0, a1);
  show("maxps256", &result, sizeof result);
}
FEATURES static void t_minpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_minpd256(a0, a1);
  show("minpd256", &result, sizeof result);
}
FEATURES static void t_minps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_minps256(a0, a1);
  show("minps256", &result, sizeof result);
}
FEATURES static void t_movmskpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  int result = __builtin_ia32_movmskpd256(a0);
  show("movmskpd256", &result, sizeof result);
}
FEATURES static void t_movmskps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  int result = __builtin_ia32_movmskps256(a0);
  show("movmskps256", &result, sizeof result);
}
FEATURES static void t_mpsadbw128(void) {
  fill(M, 4096, 2, 'f');
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  VH result = __builtin_ia32_mpsadbw128(a0, a1, 1);
  show("mpsadbw128", &result, sizeof result);
}
FEATURES static void t_mpsadbw256(void) {
  fill(M, 4096, 2, 'f');
  VB a0; fill(&a0, sizeof a0, 1, 0);
  VB a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_mpsadbw256(a0, a1, 1);
  show("mpsadbw256", &result, sizeof result);
}
FEATURES static void t_packssdw256(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_packssdw256(a0, a1);
  show("packssdw256", &result, sizeof result);
}
FEATURES static void t_packsswb256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VB result = __builtin_ia32_packsswb256(a0, a1);
  show("packsswb256", &result, sizeof result);
}
FEATURES static void t_packusdw256(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_packusdw256(a0, a1);
  show("packusdw256", &result, sizeof result);
}
FEATURES static void t_packuswb256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VB result = __builtin_ia32_packuswb256(a0, a1);
  show("packuswb256", &result, sizeof result);
}
FEATURES static void t_pavgb256(void) {
  fill(M, 4096, 2, 0);
  VC a0; fill(&a0, sizeof a0, 1, 0);
  VC a1; fill(&a1, sizeof a1, 2, 0);
  VC result = __builtin_ia32_pavgb256(a0, a1);
  show("pavgb256", &result, sizeof result);
}
FEATURES static void t_pavgw256(void) {
  fill(M, 4096, 2, 0);
  VJ a0; fill(&a0, sizeof a0, 1, 0);
  VJ a1; fill(&a1, sizeof a1, 2, 0);
  VJ result = __builtin_ia32_pavgw256(a0, a1);
  show("pavgw256", &result, sizeof result);
}
FEATURES static void t_pblendd128(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_pblendd128(a0, a1, 1);
  show("pblendd128", &result, sizeof result);
}
FEATURES static void t_pblendd256(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_pblendd256(a0, a1, 1);
  show("pblendd256", &result, sizeof result);
}
FEATURES static void t_pblendvb256(void) {
  fill(M, 4096, 2, 0);
  VB a0; fill(&a0, sizeof a0, 1, 0);
  VB a1; fill(&a1, sizeof a1, 2, 0);
  VB a2; fill(&a2, sizeof a2, 3, 0);
  VB result = __builtin_ia32_pblendvb256(a0, a1, a2);
  show("pblendvb256", &result, sizeof result);
}
FEATURES static void t_pblendw256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_pblendw256(a0, a1, 1);
  show("pblendw256", &result, sizeof result);
}
FEATURES static void t_pclmulqdq256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_pclmulqdq256(a0, a1, 1);
  show("pclmulqdq256", &result, sizeof result);
}
FEATURES static void t_pcmpestri128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = 8;
  VA a2; fill(&a2, sizeof a2, 3, 0);
  volatile int a3 = 10;
  int result = __builtin_ia32_pcmpestri128(a0, a1, a2, a3, 12);
  show("pcmpestri128", &result, sizeof result);
}
FEATURES static void t_pcmpestria128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = 8;
  VA a2; fill(&a2, sizeof a2, 3, 0);
  volatile int a3 = 10;
  int result = __builtin_ia32_pcmpestria128(a0, a1, a2, a3, 12);
  show("pcmpestria128", &result, sizeof result);
}
FEATURES static void t_pcmpestric128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = 8;
  VA a2; fill(&a2, sizeof a2, 3, 0);
  volatile int a3 = 10;
  int result = __builtin_ia32_pcmpestric128(a0, a1, a2, a3, 12);
  show("pcmpestric128", &result, sizeof result);
}
FEATURES static void t_pcmpestrio128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = 8;
  VA a2; fill(&a2, sizeof a2, 3, 0);
  volatile int a3 = 10;
  int result = __builtin_ia32_pcmpestrio128(a0, a1, a2, a3, 12);
  show("pcmpestrio128", &result, sizeof result);
}
FEATURES static void t_pcmpestris128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = 8;
  VA a2; fill(&a2, sizeof a2, 3, 0);
  volatile int a3 = 10;
  int result = __builtin_ia32_pcmpestris128(a0, a1, a2, a3, 12);
  show("pcmpestris128", &result, sizeof result);
}
FEATURES static void t_pcmpestriz128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = 8;
  VA a2; fill(&a2, sizeof a2, 3, 0);
  volatile int a3 = 10;
  int result = __builtin_ia32_pcmpestriz128(a0, a1, a2, a3, 12);
  show("pcmpestriz128", &result, sizeof result);
}
FEATURES static void t_pcmpestrm128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = 8;
  VA a2; fill(&a2, sizeof a2, 3, 0);
  volatile int a3 = 10;
  VA result = __builtin_ia32_pcmpestrm128(a0, a1, a2, a3, 12);
  show("pcmpestrm128", &result, sizeof result);
}
FEATURES static void t_pcmpistri128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  int result = __builtin_ia32_pcmpistri128(a0, a1, 12);
  show("pcmpistri128", &result, sizeof result);
}
FEATURES static void t_pcmpistria128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  int result = __builtin_ia32_pcmpistria128(a0, a1, 12);
  show("pcmpistria128", &result, sizeof result);
}
FEATURES static void t_pcmpistric128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  int result = __builtin_ia32_pcmpistric128(a0, a1, 12);
  show("pcmpistric128", &result, sizeof result);
}
FEATURES static void t_pcmpistrio128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  int result = __builtin_ia32_pcmpistrio128(a0, a1, 12);
  show("pcmpistrio128", &result, sizeof result);
}
FEATURES static void t_pcmpistris128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  int result = __builtin_ia32_pcmpistris128(a0, a1, 12);
  show("pcmpistris128", &result, sizeof result);
}
FEATURES static void t_pcmpistriz128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  int result = __builtin_ia32_pcmpistriz128(a0, a1, 12);
  show("pcmpistriz128", &result, sizeof result);
}
FEATURES static void t_pcmpistrm128(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  VA result = __builtin_ia32_pcmpistrm128(a0, a1, 12);
  show("pcmpistrm128", &result, sizeof result);
}
FEATURES static void t_pdep_di(void) {
  fill(M, 4096, 2, 'd');
  volatile unsigned long long a0 = (unsigned long long)(0x12345678abcdef);
  volatile unsigned long long a1 = (unsigned long long)(5);
  unsigned long long result = __builtin_ia32_pdep_di(a0, a1);
  show("pdep_di", &result, sizeof result);
}
FEATURES static void t_pdep_si(void) {
  fill(M, 4096, 2, 'd');
  volatile unsigned int a0 = (unsigned int)(0x12345678abcdef);
  volatile unsigned int a1 = (unsigned int)(5);
  unsigned int result = __builtin_ia32_pdep_si(a0, a1);
  show("pdep_si", &result, sizeof result);
}
FEATURES static void t_permdf256(void) {
  fill(M, 4096, 2, 0);
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE result = __builtin_ia32_permdf256(a0, 1);
  show("permdf256", &result, sizeof result);
}
FEATURES static void t_permdi256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS result = __builtin_ia32_permdi256(a0, 1);
  show("permdi256", &result, sizeof result);
}
FEATURES static void t_permvarsf256(void) {
  fill(M, 4096, 2, 0);
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VG result = __builtin_ia32_permvarsf256(a0, a1);
  show("permvarsf256", &result, sizeof result);
}
FEATURES static void t_permvarsi256(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_permvarsi256(a0, a1);
  show("permvarsi256", &result, sizeof result);
}
FEATURES static void t_pext_di(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a0 = (unsigned long long)(0x12345678abcdef);
  volatile unsigned long long a1 = (unsigned long long)(5);
  unsigned long long result = __builtin_ia32_pext_di(a0, a1);
  show("pext_di", &result, sizeof result);
}
FEATURES static void t_pext_si(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned int a0 = (unsigned int)(0x12345678abcdef);
  volatile unsigned int a1 = (unsigned int)(5);
  unsigned int result = __builtin_ia32_pext_si(a0, a1);
  show("pext_si", &result, sizeof result);
}
FEATURES static void t_phaddd256(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_phaddd256(a0, a1);
  show("phaddd256", &result, sizeof result);
}
FEATURES static void t_phaddsw256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_phaddsw256(a0, a1);
  show("phaddsw256", &result, sizeof result);
}
FEATURES static void t_phaddw256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_phaddw256(a0, a1);
  show("phaddw256", &result, sizeof result);
}
FEATURES static void t_phsubd256(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_phsubd256(a0, a1);
  show("phsubd256", &result, sizeof result);
}
FEATURES static void t_phsubsw256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_phsubsw256(a0, a1);
  show("phsubsw256", &result, sizeof result);
}
FEATURES static void t_phsubw256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_phsubw256(a0, a1);
  show("phsubw256", &result, sizeof result);
}
FEATURES static void t_pmaddubsw256(void) {
  fill(M, 4096, 2, 0);
  VB a0; fill(&a0, sizeof a0, 1, 0);
  VB a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_pmaddubsw256(a0, a1);
  show("pmaddubsw256", &result, sizeof result);
}
FEATURES static void t_pmaddwd256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_pmaddwd256(a0, a1);
  show("pmaddwd256", &result, sizeof result);
}
FEATURES static void t_pmuldq256(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_pmuldq256(a0, a1);
  show("pmuldq256", &result, sizeof result);
}
FEATURES static void t_pmulhrsw256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_pmulhrsw256(a0, a1);
  show("pmulhrsw256", &result, sizeof result);
}
FEATURES static void t_pmulhuw256(void) {
  fill(M, 4096, 2, 0);
  VJ a0; fill(&a0, sizeof a0, 1, 0);
  VJ a1; fill(&a1, sizeof a1, 2, 0);
  VJ result = __builtin_ia32_pmulhuw256(a0, a1);
  show("pmulhuw256", &result, sizeof result);
}
FEATURES static void t_pmulhw256(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_pmulhw256(a0, a1);
  show("pmulhw256", &result, sizeof result);
}
FEATURES static void t_psadbw256(void) {
  fill(M, 4096, 2, 'f');
  VC a0; fill(&a0, sizeof a0, 1, 0);
  VC a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_psadbw256(a0, a1);
  show("psadbw256", &result, sizeof result);
}
FEATURES static void t_pshufhw256(void) {
  fill(M, 4096, 2, 'f');
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI result = __builtin_ia32_pshufhw256(a0, 1);
  show("pshufhw256", &result, sizeof result);
}
FEATURES static void t_pshuflw256(void) {
  fill(M, 4096, 2, 'f');
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI result = __builtin_ia32_pshuflw256(a0, 1);
  show("pshuflw256", &result, sizeof result);
}
FEATURES static void t_psignb256(void) {
  fill(M, 4096, 2, 'f');
  VB a0; fill(&a0, sizeof a0, 1, 0);
  VB a1; fill(&a1, sizeof a1, 2, 0);
  VB result = __builtin_ia32_psignb256(a0, a1);
  show("psignb256", &result, sizeof result);
}
FEATURES static void t_psignd256(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_psignd256(a0, a1);
  show("psignd256", &result, sizeof result);
}
FEATURES static void t_psignw256(void) {
  fill(M, 4096, 2, 'f');
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VI a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_psignw256(a0, a1);
  show("psignw256", &result, sizeof result);
}
FEATURES static void t_pslld256(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_pslld256(a0, a1);
  show("pslld256", &result, sizeof result);
}
FEATURES static void t_pslldi256(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = (int)(5);
  VX result = __builtin_ia32_pslldi256(a0, a1);
  show("pslldi256", &result, sizeof result);
}
FEATURES static void t_pslldqi256_byteshift(void) {
  fill(M, 4096, 2, 'f');
  VB a0; fill(&a0, sizeof a0, 1, 0);
  VB result = __builtin_ia32_pslldqi256_byteshift(a0, 3);
  show("pslldqi256_byteshift", &result, sizeof result);
}
FEATURES static void t_psllq256(void) {
  fill(M, 4096, 2, 'f');
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_psllq256(a0, a1);
  show("psllq256", &result, sizeof result);
}
FEATURES static void t_psllv2di(void) {
  fill(M, 4096, 2, 'f');
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VR result = __builtin_ia32_psllv2di(a0, a1);
  show("psllv2di", &result, sizeof result);
}
FEATURES static void t_psllv4di(void) {
  fill(M, 4096, 2, 'f');
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_psllv4di(a0, a1);
  show("psllv4di", &result, sizeof result);
}
FEATURES static void t_psllv4si(void) {
  fill(M, 4096, 2, 'f');
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_psllv4si(a0, a1);
  show("psllv4si", &result, sizeof result);
}
FEATURES static void t_psllv8si(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_psllv8si(a0, a1);
  show("psllv8si", &result, sizeof result);
}
FEATURES static void t_psllw256(void) {
  fill(M, 4096, 2, 'f');
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VH a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_psllw256(a0, a1);
  show("psllw256", &result, sizeof result);
}
FEATURES static void t_psrad256(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_psrad256(a0, a1);
  show("psrad256", &result, sizeof result);
}
FEATURES static void t_psradi256(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = (int)(5);
  VX result = __builtin_ia32_psradi256(a0, a1);
  show("psradi256", &result, sizeof result);
}
FEATURES static void t_psrav4si(void) {
  fill(M, 4096, 2, 'f');
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_psrav4si(a0, a1);
  show("psrav4si", &result, sizeof result);
}
FEATURES static void t_psrav8si(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_psrav8si(a0, a1);
  show("psrav8si", &result, sizeof result);
}
FEATURES static void t_psraw256(void) {
  fill(M, 4096, 2, 'f');
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VH a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_psraw256(a0, a1);
  show("psraw256", &result, sizeof result);
}
FEATURES static void t_psrawi256(void) {
  fill(M, 4096, 2, 'f');
  VI a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = (int)(5);
  VI result = __builtin_ia32_psrawi256(a0, a1);
  show("psrawi256", &result, sizeof result);
}
FEATURES static void t_psrld256(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_psrld256(a0, a1);
  show("psrld256", &result, sizeof result);
}
FEATURES static void t_psrldi256(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = (int)(5);
  VX result = __builtin_ia32_psrldi256(a0, a1);
  show("psrldi256", &result, sizeof result);
}
FEATURES static void t_psrldqi256_byteshift(void) {
  fill(M, 4096, 2, 'f');
  VB a0; fill(&a0, sizeof a0, 1, 0);
  VB result = __builtin_ia32_psrldqi256_byteshift(a0, 3);
  show("psrldqi256_byteshift", &result, sizeof result);
}
FEATURES static void t_psrlq256(void) {
  fill(M, 4096, 2, 'f');
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_psrlq256(a0, a1);
  show("psrlq256", &result, sizeof result);
}
FEATURES static void t_psrlv2di(void) {
  fill(M, 4096, 2, 'f');
  VR a0; fill(&a0, sizeof a0, 1, 0);
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VR result = __builtin_ia32_psrlv2di(a0, a1);
  show("psrlv2di", &result, sizeof result);
}
FEATURES static void t_psrlv4di(void) {
  fill(M, 4096, 2, 'f');
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VS result = __builtin_ia32_psrlv4di(a0, a1);
  show("psrlv4di", &result, sizeof result);
}
FEATURES static void t_psrlv4si(void) {
  fill(M, 4096, 2, 'f');
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_psrlv4si(a0, a1);
  show("psrlv4si", &result, sizeof result);
}
FEATURES static void t_psrlv8si(void) {
  fill(M, 4096, 2, 'f');
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_psrlv8si(a0, a1);
  show("psrlv8si", &result, sizeof result);
}
FEATURES static void t_psrlw256(void) {
  fill(M, 4096, 2, 'f');
  VI a0; fill(&a0, sizeof a0, 1, 0);
  VH a1; fill(&a1, sizeof a1, 2, 0);
  VI result = __builtin_ia32_psrlw256(a0, a1);
  show("psrlw256", &result, sizeof result);
}
FEATURES static void t_ptestc256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  int result = __builtin_ia32_ptestc256(a0, a1);
  show("ptestc256", &result, sizeof result);
}
FEATURES static void t_ptestnzc256(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  VS a1; fill(&a1, sizeof a1, 2, 0);
  int result = __builtin_ia32_ptestnzc256(a0, a1);
  show("ptestnzc256", &result, sizeof result);
}
FEATURES static void t_rcpps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG result = __builtin_ia32_rcpps256(a0);
  show("rcpps256", &result, sizeof result);
}
FEATURES static void t_rdpid(void) {
  fill(M, 4096, 2, 0);
  unsigned int result = __builtin_ia32_rdpid();
  (void)result; show("rdpid", "", 0);
}
FEATURES static void t_rdrand16_step(void) {
  fill(M, 4096, 2, 0);
  unsigned int result = __builtin_ia32_rdrand16_step((void*)M);
  (void)result; show("rdrand16_step", "", 0);
}
FEATURES static void t_rdrand32_step(void) {
  fill(M, 4096, 2, 0);
  unsigned int result = __builtin_ia32_rdrand32_step((void*)M);
  (void)result; show("rdrand32_step", "", 0);
}
FEATURES static void t_rdrand64_step(void) {
  fill(M, 4096, 2, 0);
  unsigned int result = __builtin_ia32_rdrand64_step((void*)M);
  (void)result; show("rdrand64_step", "", 0);
}
FEATURES static void t_rdseed16_step(void) {
  fill(M, 4096, 2, 0);
  unsigned int result = __builtin_ia32_rdseed16_step((void*)M);
  (void)result; show("rdseed16_step", "", 0);
}
FEATURES static void t_rdseed32_step(void) {
  fill(M, 4096, 2, 0);
  unsigned int result = __builtin_ia32_rdseed32_step((void*)M);
  (void)result; show("rdseed32_step", "", 0);
}
FEATURES static void t_rdseed64_step(void) {
  fill(M, 4096, 2, 0);
  unsigned int result = __builtin_ia32_rdseed64_step((void*)M);
  (void)result; show("rdseed64_step", "", 0);
}
FEATURES static void t_rdtsc(void) {
  fill(M, 4096, 2, 0);
  unsigned long long result = __builtin_ia32_rdtsc();
  (void)result; show("rdtsc", "", 0);
}
FEATURES static void t_rdtscp(void) {
  fill(M, 4096, 2, 0);
  unsigned long long result = __builtin_ia32_rdtscp((void*)M);
  (void)result; show("rdtscp", "", 0);
}
FEATURES static void t_readeflags_u64(void) {
  fill(M, 4096, 2, 0);
  unsigned long long result = __builtin_ia32_readeflags_u64();
  (void)result; show("readeflags_u64", "", 0);
}
FEATURES static void t_roundpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE result = __builtin_ia32_roundpd256(a0, 1);
  show("roundpd256", &result, sizeof result);
}
FEATURES static void t_roundps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG result = __builtin_ia32_roundps256(a0, 1);
  show("roundps256", &result, sizeof result);
}
FEATURES static void t_rsqrtps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG result = __builtin_ia32_rsqrtps256(a0);
  show("rsqrtps256", &result, sizeof result);
}
FEATURES static void t_sha1msg1(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_sha1msg1(a0, a1);
  show("sha1msg1", &result, sizeof result);
}
FEATURES static void t_sha1msg2(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_sha1msg2(a0, a1);
  show("sha1msg2", &result, sizeof result);
}
FEATURES static void t_sha1nexte(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_sha1nexte(a0, a1);
  show("sha1nexte", &result, sizeof result);
}
FEATURES static void t_sha1rnds4(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_sha1rnds4(a0, a1, 2);
  show("sha1rnds4", &result, sizeof result);
}
FEATURES static void t_sha256msg1(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_sha256msg1(a0, a1);
  show("sha256msg1", &result, sizeof result);
}
FEATURES static void t_sha256msg2(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW result = __builtin_ia32_sha256msg2(a0, a1);
  show("sha256msg2", &result, sizeof result);
}
FEATURES static void t_sha256rnds2(void) {
  fill(M, 4096, 2, 0);
  VW a0; fill(&a0, sizeof a0, 1, 0);
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VW a2; fill(&a2, sizeof a2, 3, 0);
  VW result = __builtin_ia32_sha256rnds2(a0, a1, a2);
  show("sha256rnds2", &result, sizeof result);
}
FEATURES static void t_shufpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_shufpd256(a0, a1, 1);
  show("shufpd256", &result, sizeof result);
}
FEATURES static void t_shufps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_shufps256(a0, a1, 1);
  show("shufps256", &result, sizeof result);
}
FEATURES static void t_undef128(void) {
  fill(M, 4096, 2, 0);
  VD result = __builtin_ia32_undef128();
  (void)result; show("undef128", "", 0);
}
FEATURES static void t_undef256(void) {
  fill(M, 4096, 2, 0);
  VE result = __builtin_ia32_undef256();
  (void)result; show("undef256", "", 0);
}
FEATURES static void t_vcvtps2ph(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VH result = __builtin_ia32_vcvtps2ph(a0, 1);
  show("vcvtps2ph", &result, sizeof result);
}
FEATURES static void t_vcvtps2ph256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VH result = __builtin_ia32_vcvtps2ph256(a0, 1);
  show("vcvtps2ph256", &result, sizeof result);
}
FEATURES static void t_vec_ext_v16hi(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  short result = __builtin_ia32_vec_ext_v16hi(a0, 1);
  show("vec_ext_v16hi", &result, sizeof result);
}
FEATURES static void t_vec_ext_v32qi(void) {
  fill(M, 4096, 2, 0);
  VB a0; fill(&a0, sizeof a0, 1, 0);
  char result = __builtin_ia32_vec_ext_v32qi(a0, 1);
  show("vec_ext_v32qi", &result, sizeof result);
}
FEATURES static void t_vec_ext_v4di(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  long long result = __builtin_ia32_vec_ext_v4di(a0, 1);
  show("vec_ext_v4di", &result, sizeof result);
}
FEATURES static void t_vec_ext_v8si(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  int result = __builtin_ia32_vec_ext_v8si(a0, 1);
  show("vec_ext_v8si", &result, sizeof result);
}
FEATURES static void t_vec_set_v16hi(void) {
  fill(M, 4096, 2, 0);
  VI a0; fill(&a0, sizeof a0, 1, 0);
  volatile short a1 = (short)(5);
  VI result = __builtin_ia32_vec_set_v16hi(a0, a1, 1);
  show("vec_set_v16hi", &result, sizeof result);
}
FEATURES static void t_vec_set_v32qi(void) {
  fill(M, 4096, 2, 0);
  VB a0; fill(&a0, sizeof a0, 1, 0);
  volatile char a1 = (char)(5);
  VB result = __builtin_ia32_vec_set_v32qi(a0, a1, 1);
  show("vec_set_v32qi", &result, sizeof result);
}
FEATURES static void t_vec_set_v4di(void) {
  fill(M, 4096, 2, 0);
  VS a0; fill(&a0, sizeof a0, 1, 0);
  volatile long long a1 = (long long)(5);
  VS result = __builtin_ia32_vec_set_v4di(a0, a1, 1);
  show("vec_set_v4di", &result, sizeof result);
}
FEATURES static void t_vec_set_v8si(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  volatile int a1 = (int)(5);
  VX result = __builtin_ia32_vec_set_v8si(a0, a1, 1);
  show("vec_set_v8si", &result, sizeof result);
}
FEATURES static void t_vextractf128_pd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VD result = __builtin_ia32_vextractf128_pd256(a0, 1);
  show("vextractf128_pd256", &result, sizeof result);
}
FEATURES static void t_vextractf128_ps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VF result = __builtin_ia32_vextractf128_ps256(a0, 1);
  show("vextractf128_ps256", &result, sizeof result);
}
FEATURES static void t_vfmaddsubpd(void) {
  fill(M, 4096, 2, 'd');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VD a1; fill(&a1, sizeof a1, 2, 'd');
  VD a2; fill(&a2, sizeof a2, 3, 'd');
  VD result = __builtin_ia32_vfmaddsubpd(a0, a1, a2);
  show("vfmaddsubpd", &result, sizeof result);
}
FEATURES static void t_vfmaddsubpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE a2; fill(&a2, sizeof a2, 3, 'd');
  VE result = __builtin_ia32_vfmaddsubpd256(a0, a1, a2);
  show("vfmaddsubpd256", &result, sizeof result);
}
FEATURES static void t_vfmaddsubps(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VF a1; fill(&a1, sizeof a1, 2, 'f');
  VF a2; fill(&a2, sizeof a2, 3, 'f');
  VF result = __builtin_ia32_vfmaddsubps(a0, a1, a2);
  show("vfmaddsubps", &result, sizeof result);
}
FEATURES static void t_vfmaddsubps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG a2; fill(&a2, sizeof a2, 3, 'f');
  VG result = __builtin_ia32_vfmaddsubps256(a0, a1, a2);
  show("vfmaddsubps256", &result, sizeof result);
}
FEATURES static void t_vgf2p8affineinvqb_v16qi(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  VA result = __builtin_ia32_vgf2p8affineinvqb_v16qi(a0, a1, 1);
  show("vgf2p8affineinvqb_v16qi", &result, sizeof result);
}
FEATURES static void t_vgf2p8affineinvqb_v32qi(void) {
  fill(M, 4096, 2, 0);
  VB a0; fill(&a0, sizeof a0, 1, 0);
  VB a1; fill(&a1, sizeof a1, 2, 0);
  VB result = __builtin_ia32_vgf2p8affineinvqb_v32qi(a0, a1, 1);
  show("vgf2p8affineinvqb_v32qi", &result, sizeof result);
}
FEATURES static void t_vgf2p8affineqb_v16qi(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  VA result = __builtin_ia32_vgf2p8affineqb_v16qi(a0, a1, 1);
  show("vgf2p8affineqb_v16qi", &result, sizeof result);
}
FEATURES static void t_vgf2p8affineqb_v32qi(void) {
  fill(M, 4096, 2, 0);
  VB a0; fill(&a0, sizeof a0, 1, 0);
  VB a1; fill(&a1, sizeof a1, 2, 0);
  VB result = __builtin_ia32_vgf2p8affineqb_v32qi(a0, a1, 1);
  show("vgf2p8affineqb_v32qi", &result, sizeof result);
}
FEATURES static void t_vgf2p8mulb_v16qi(void) {
  fill(M, 4096, 2, 0);
  VA a0; fill(&a0, sizeof a0, 1, 0);
  VA a1; fill(&a1, sizeof a1, 2, 0);
  VA result = __builtin_ia32_vgf2p8mulb_v16qi(a0, a1);
  show("vgf2p8mulb_v16qi", &result, sizeof result);
}
FEATURES static void t_vgf2p8mulb_v32qi(void) {
  fill(M, 4096, 2, 0);
  VB a0; fill(&a0, sizeof a0, 1, 0);
  VB a1; fill(&a1, sizeof a1, 2, 0);
  VB result = __builtin_ia32_vgf2p8mulb_v32qi(a0, a1);
  show("vgf2p8mulb_v32qi", &result, sizeof result);
}
FEATURES static void t_vinsertf128_pd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VD a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_vinsertf128_pd256(a0, a1, 1);
  show("vinsertf128_pd256", &result, sizeof result);
}
FEATURES static void t_vinsertf128_ps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VF a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_vinsertf128_ps256(a0, a1, 1);
  show("vinsertf128_ps256", &result, sizeof result);
}
FEATURES static void t_vperm2f128_pd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  VE result = __builtin_ia32_vperm2f128_pd256(a0, a1, 1);
  show("vperm2f128_pd256", &result, sizeof result);
}
FEATURES static void t_vperm2f128_ps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  VG result = __builtin_ia32_vperm2f128_ps256(a0, a1, 1);
  show("vperm2f128_ps256", &result, sizeof result);
}
FEATURES static void t_vperm2f128_si256(void) {
  fill(M, 4096, 2, 0);
  VX a0; fill(&a0, sizeof a0, 1, 0);
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VX result = __builtin_ia32_vperm2f128_si256(a0, a1, 1);
  show("vperm2f128_si256", &result, sizeof result);
}
FEATURES static void t_vpermilpd(void) {
  fill(M, 4096, 2, 'd');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VD result = __builtin_ia32_vpermilpd(a0, 1);
  show("vpermilpd", &result, sizeof result);
}
FEATURES static void t_vpermilpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE result = __builtin_ia32_vpermilpd256(a0, 1);
  show("vpermilpd256", &result, sizeof result);
}
FEATURES static void t_vpermilps(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VF result = __builtin_ia32_vpermilps(a0, 1);
  show("vpermilps", &result, sizeof result);
}
FEATURES static void t_vpermilps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG result = __builtin_ia32_vpermilps256(a0, 1);
  show("vpermilps256", &result, sizeof result);
}
FEATURES static void t_vpermilvarpd(void) {
  fill(M, 4096, 2, 'd');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VR a1; fill(&a1, sizeof a1, 2, 0);
  VD result = __builtin_ia32_vpermilvarpd(a0, a1);
  show("vpermilvarpd", &result, sizeof result);
}
FEATURES static void t_vpermilvarpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VS a1; fill(&a1, sizeof a1, 2, 0);
  VE result = __builtin_ia32_vpermilvarpd256(a0, a1);
  show("vpermilvarpd256", &result, sizeof result);
}
FEATURES static void t_vpermilvarps(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VW a1; fill(&a1, sizeof a1, 2, 0);
  VF result = __builtin_ia32_vpermilvarps(a0, a1);
  show("vpermilvarps", &result, sizeof result);
}
FEATURES static void t_vpermilvarps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VX a1; fill(&a1, sizeof a1, 2, 0);
  VG result = __builtin_ia32_vpermilvarps256(a0, a1);
  show("vpermilvarps256", &result, sizeof result);
}
FEATURES static void t_vtestcpd(void) {
  fill(M, 4096, 2, 'd');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VD a1; fill(&a1, sizeof a1, 2, 'd');
  int result = __builtin_ia32_vtestcpd(a0, a1);
  show("vtestcpd", &result, sizeof result);
}
FEATURES static void t_vtestcpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  int result = __builtin_ia32_vtestcpd256(a0, a1);
  show("vtestcpd256", &result, sizeof result);
}
FEATURES static void t_vtestcps(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VF a1; fill(&a1, sizeof a1, 2, 'f');
  int result = __builtin_ia32_vtestcps(a0, a1);
  show("vtestcps", &result, sizeof result);
}
FEATURES static void t_vtestcps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  int result = __builtin_ia32_vtestcps256(a0, a1);
  show("vtestcps256", &result, sizeof result);
}
FEATURES static void t_vtestnzcpd(void) {
  fill(M, 4096, 2, 'd');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VD a1; fill(&a1, sizeof a1, 2, 'd');
  int result = __builtin_ia32_vtestnzcpd(a0, a1);
  show("vtestnzcpd", &result, sizeof result);
}
FEATURES static void t_vtestnzcpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  int result = __builtin_ia32_vtestnzcpd256(a0, a1);
  show("vtestnzcpd256", &result, sizeof result);
}
FEATURES static void t_vtestnzcps(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VF a1; fill(&a1, sizeof a1, 2, 'f');
  int result = __builtin_ia32_vtestnzcps(a0, a1);
  show("vtestnzcps", &result, sizeof result);
}
FEATURES static void t_vtestnzcps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  int result = __builtin_ia32_vtestnzcps256(a0, a1);
  show("vtestnzcps256", &result, sizeof result);
}
FEATURES static void t_vtestzpd(void) {
  fill(M, 4096, 2, 'd');
  VD a0; fill(&a0, sizeof a0, 1, 'd');
  VD a1; fill(&a1, sizeof a1, 2, 'd');
  int result = __builtin_ia32_vtestzpd(a0, a1);
  show("vtestzpd", &result, sizeof result);
}
FEATURES static void t_vtestzpd256(void) {
  fill(M, 4096, 2, 'd');
  VE a0; fill(&a0, sizeof a0, 1, 'd');
  VE a1; fill(&a1, sizeof a1, 2, 'd');
  int result = __builtin_ia32_vtestzpd256(a0, a1);
  show("vtestzpd256", &result, sizeof result);
}
FEATURES static void t_vtestzps(void) {
  fill(M, 4096, 2, 'f');
  VF a0; fill(&a0, sizeof a0, 1, 'f');
  VF a1; fill(&a1, sizeof a1, 2, 'f');
  int result = __builtin_ia32_vtestzps(a0, a1);
  show("vtestzps", &result, sizeof result);
}
FEATURES static void t_vtestzps256(void) {
  fill(M, 4096, 2, 'f');
  VG a0; fill(&a0, sizeof a0, 1, 'f');
  VG a1; fill(&a1, sizeof a1, 2, 'f');
  int result = __builtin_ia32_vtestzps256(a0, a1);
  show("vtestzps256", &result, sizeof result);
}
FEATURES static void t_vzeroall(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_vzeroall();
  show("vzeroall", M, 128);
}
FEATURES static void t_vzeroupper(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_vzeroupper();
  show("vzeroupper", M, 128);
}
FEATURES static void t_xgetbv(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned a0 = 0;
  unsigned long long result = __builtin_ia32_xgetbv(a0);
  (void)result; show("xgetbv", "", 0);
}
FEATURES static void t_xsave(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a1 = (unsigned long long)(5);
  __builtin_ia32_xsave((void*)M, a1);
}
FEATURES static void t_xsave64(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a1 = (unsigned long long)(5);
  __builtin_ia32_xsave64((void*)M, a1);
}
FEATURES static void t_xsavec(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a1 = (unsigned long long)(5);
  __builtin_ia32_xsavec((void*)M, a1);
}
FEATURES static void t_xsavec64(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a1 = (unsigned long long)(5);
  __builtin_ia32_xsavec64((void*)M, a1);
}
FEATURES static void t_xsaveopt(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a1 = (unsigned long long)(5);
  __builtin_ia32_xsaveopt((void*)M, a1);
}
FEATURES static void t_xsaveopt64(void) {
  fill(M, 4096, 2, 0);
  volatile unsigned long long a1 = (unsigned long long)(5);
  __builtin_ia32_xsaveopt64((void*)M, a1);
}
static void (*volatile const tests[])(void) = {
  t_addsubpd256,
  t_addsubps256,
  t_aesdec128,
  t_aesdec256,
  t_aesdeclast128,
  t_aesdeclast256,
  t_aesenc128,
  t_aesenc256,
  t_aesenclast128,
  t_aesenclast256,
  t_aesimc128,
  t_aeskeygenassist128,
  t_bextr_u32,
  t_bextr_u64,
  t_blendpd256,
  t_blendps256,
  t_blendvpd256,
  t_blendvps256,
  t_bzhi_di,
  t_bzhi_si,
  t_clflushopt,
  t_clwb,
  t_cmppd,
  t_cmppd256,
  t_cmpps,
  t_cmpps256,
  t_cmpsd,
  t_cmpss,
  t_crc32di,
  t_crc32hi,
  t_crc32qi,
  t_crc32si,
  t_cvtpd2dq256,
  t_cvtpd2ps256,
  t_cvtps2dq256,
  t_cvttpd2dq256,
  t_cvttps2dq256,
  t_dpps256,
  t_emms,
  t_extract128i256,
  t_fxsave,
  t_fxsave64,
  t_gatherd_d,
  t_gatherd_d256,
  t_gatherd_pd,
  t_gatherd_pd256,
  t_gatherd_ps,
  t_gatherd_ps256,
  t_gatherd_q,
  t_gatherd_q256,
  t_gatherq_d,
  t_gatherq_d256,
  t_gatherq_pd,
  t_gatherq_pd256,
  t_gatherq_ps,
  t_gatherq_ps256,
  t_gatherq_q,
  t_gatherq_q256,
  t_haddpd256,
  t_haddps256,
  t_hsubpd256,
  t_hsubps256,
  t_lddqu256,
  t_maskloadd,
  t_maskloadd256,
  t_maskloadpd,
  t_maskloadpd256,
  t_maskloadps,
  t_maskloadps256,
  t_maskloadq,
  t_maskloadq256,
  t_maskmovdqu,
  t_maskstored,
  t_maskstored256,
  t_maskstorepd,
  t_maskstorepd256,
  t_maskstoreps,
  t_maskstoreps256,
  t_maskstoreq,
  t_maskstoreq256,
  t_maxpd256,
  t_maxps256,
  t_minpd256,
  t_minps256,
  t_movmskpd256,
  t_movmskps256,
  t_mpsadbw128,
  t_mpsadbw256,
  t_packssdw256,
  t_packsswb256,
  t_packusdw256,
  t_packuswb256,
  t_pavgb256,
  t_pavgw256,
  t_pblendd128,
  t_pblendd256,
  t_pblendvb256,
  t_pblendw256,
  t_pclmulqdq256,
  t_pcmpestri128,
  t_pcmpestria128,
  t_pcmpestric128,
  t_pcmpestrio128,
  t_pcmpestris128,
  t_pcmpestriz128,
  t_pcmpestrm128,
  t_pcmpistri128,
  t_pcmpistria128,
  t_pcmpistric128,
  t_pcmpistrio128,
  t_pcmpistris128,
  t_pcmpistriz128,
  t_pcmpistrm128,
  t_pdep_di,
  t_pdep_si,
  t_permdf256,
  t_permdi256,
  t_permvarsf256,
  t_permvarsi256,
  t_pext_di,
  t_pext_si,
  t_phaddd256,
  t_phaddsw256,
  t_phaddw256,
  t_phsubd256,
  t_phsubsw256,
  t_phsubw256,
  t_pmaddubsw256,
  t_pmaddwd256,
  t_pmuldq256,
  t_pmulhrsw256,
  t_pmulhuw256,
  t_pmulhw256,
  t_psadbw256,
  t_pshufhw256,
  t_pshuflw256,
  t_psignb256,
  t_psignd256,
  t_psignw256,
  t_pslld256,
  t_pslldi256,
  t_pslldqi256_byteshift,
  t_psllq256,
  t_psllv2di,
  t_psllv4di,
  t_psllv4si,
  t_psllv8si,
  t_psllw256,
  t_psrad256,
  t_psradi256,
  t_psrav4si,
  t_psrav8si,
  t_psraw256,
  t_psrawi256,
  t_psrld256,
  t_psrldi256,
  t_psrldqi256_byteshift,
  t_psrlq256,
  t_psrlv2di,
  t_psrlv4di,
  t_psrlv4si,
  t_psrlv8si,
  t_psrlw256,
  t_ptestc256,
  t_ptestnzc256,
  t_rcpps256,
  t_rdpid,
  t_rdrand16_step,
  t_rdrand32_step,
  t_rdrand64_step,
  t_rdseed16_step,
  t_rdseed32_step,
  t_rdseed64_step,
  t_rdtsc,
  t_rdtscp,
  t_readeflags_u64,
  t_roundpd256,
  t_roundps256,
  t_rsqrtps256,
  t_sha1msg1,
  t_sha1msg2,
  t_sha1nexte,
  t_sha1rnds4,
  t_sha256msg1,
  t_sha256msg2,
  t_sha256rnds2,
  t_shufpd256,
  t_shufps256,
  t_undef128,
  t_undef256,
  t_vcvtps2ph,
  t_vcvtps2ph256,
  t_vec_ext_v16hi,
  t_vec_ext_v32qi,
  t_vec_ext_v4di,
  t_vec_ext_v8si,
  t_vec_set_v16hi,
  t_vec_set_v32qi,
  t_vec_set_v4di,
  t_vec_set_v8si,
  t_vextractf128_pd256,
  t_vextractf128_ps256,
  t_vfmaddsubpd,
  t_vfmaddsubpd256,
  t_vfmaddsubps,
  t_vfmaddsubps256,
  t_vgf2p8affineinvqb_v16qi,
  t_vgf2p8affineinvqb_v32qi,
  t_vgf2p8affineqb_v16qi,
  t_vgf2p8affineqb_v32qi,
  t_vgf2p8mulb_v16qi,
  t_vgf2p8mulb_v32qi,
  t_vinsertf128_pd256,
  t_vinsertf128_ps256,
  t_vperm2f128_pd256,
  t_vperm2f128_ps256,
  t_vperm2f128_si256,
  t_vpermilpd,
  t_vpermilpd256,
  t_vpermilps,
  t_vpermilps256,
  t_vpermilvarpd,
  t_vpermilvarpd256,
  t_vpermilvarps,
  t_vpermilvarps256,
  t_vtestcpd,
  t_vtestcpd256,
  t_vtestcps,
  t_vtestcps256,
  t_vtestnzcpd,
  t_vtestnzcpd256,
  t_vtestnzcps,
  t_vtestnzcps256,
  t_vtestzpd,
  t_vtestzpd256,
  t_vtestzps,
  t_vtestzps256,
  t_vzeroall,
  t_vzeroupper,
  t_xgetbv,
  t_xsave,
  t_xsave64,
  t_xsavec,
  t_xsavec64,
  t_xsaveopt,
  t_xsaveopt64};
int main(void) {
  for (int i = 0; i < 246; ++i) { printf("%d ", i); fflush(0); tests[i](); }
  return 0;
}
#else
#endif
