// The other __builtin_ia32_ functions: compiled only, for their encodings.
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
FEATURES void t_fxrstor(void* p) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_fxrstor(p);
}
FEATURES void t_fxrstor64(void* p) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_fxrstor64(p);
}
FEATURES void t_monitor(void* p, unsigned int a1, unsigned int a2) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_monitor(p, a1, a2);
}
FEATURES void t_monitorx(void* p, unsigned int a1, unsigned int a2) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_monitorx(p, a1, a2);
}
FEATURES void t_mwait(unsigned int a0, unsigned int a1) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_mwait(a0, a1);
}
FEATURES void t_mwaitx(unsigned int a0, unsigned int a1, unsigned int a2) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_mwaitx(a0, a1, a2);
}
FEATURES void t_rdfsbase32(void) {
  fill(M, 4096, 2, 0);
  unsigned int result = __builtin_ia32_rdfsbase32();
  show("rdfsbase32", &result, sizeof result);
}
FEATURES void t_rdfsbase64(void) {
  fill(M, 4096, 2, 0);
  unsigned long long result = __builtin_ia32_rdfsbase64();
  show("rdfsbase64", &result, sizeof result);
}
FEATURES void t_rdgsbase32(void) {
  fill(M, 4096, 2, 0);
  unsigned int result = __builtin_ia32_rdgsbase32();
  show("rdgsbase32", &result, sizeof result);
}
FEATURES void t_rdgsbase64(void) {
  fill(M, 4096, 2, 0);
  unsigned long long result = __builtin_ia32_rdgsbase64();
  show("rdgsbase64", &result, sizeof result);
}
FEATURES void t_rdpmc(int a0) {
  fill(M, 4096, 2, 0);
  unsigned long long result = __builtin_ia32_rdpmc(a0);
  show("rdpmc", &result, sizeof result);
}
FEATURES void t_serialize(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_serialize();
}
FEATURES void t_tpause(unsigned int a0, unsigned int a1, unsigned int a2) {
  fill(M, 4096, 2, 0);
  unsigned char result = __builtin_ia32_tpause(a0, a1, a2);
  show("tpause", &result, sizeof result);
}
FEATURES void t_umonitor(void* p) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_umonitor(p);
}
FEATURES void t_umwait(unsigned int a0, unsigned int a1, unsigned int a2) {
  fill(M, 4096, 2, 0);
  unsigned char result = __builtin_ia32_umwait(a0, a1, a2);
  show("umwait", &result, sizeof result);
}
FEATURES void t_wbinvd(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_wbinvd();
}
FEATURES void t_wrfsbase32(unsigned int a0) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_wrfsbase32(a0);
}
FEATURES void t_wrfsbase64(unsigned long long a0) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_wrfsbase64(a0);
}
FEATURES void t_wrgsbase32(unsigned int a0) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_wrgsbase32(a0);
}
FEATURES void t_wrgsbase64(unsigned long long a0) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_wrgsbase64(a0);
}
FEATURES void t_writeeflags_u64(unsigned long long a0) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_writeeflags_u64(a0);
}
FEATURES void t_xabort(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_xabort(1);
}
FEATURES void t_xbegin(void) {
  fill(M, 4096, 2, 0);
  int result = __builtin_ia32_xbegin();
  show("xbegin", &result, sizeof result);
}
FEATURES void t_xend(void) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_xend();
}
FEATURES void t_xrstor(void* p, unsigned long long a1) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_xrstor(p, a1);
}
FEATURES void t_xrstor64(void* p, unsigned long long a1) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_xrstor64(p, a1);
}
FEATURES void t_xrstors(void* p, unsigned long long a1) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_xrstors(p, a1);
}
FEATURES void t_xrstors64(void* p, unsigned long long a1) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_xrstors64(p, a1);
}
FEATURES void t_xsaves(void* p, unsigned long long a1) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_xsaves(p, a1);
}
FEATURES void t_xsaves64(void* p, unsigned long long a1) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_xsaves64(p, a1);
}
FEATURES void t_xsetbv(unsigned int a0, unsigned long long a1) {
  fill(M, 4096, 2, 0);
  __builtin_ia32_xsetbv(a0, a1);
}
FEATURES void t_xtest(void) {
  fill(M, 4096, 2, 0);
  int result = __builtin_ia32_xtest();
  show("xtest", &result, sizeof result);
}
