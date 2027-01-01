// Widening halves, which needs no compiler runtime: every value, against F16C.
extern "C" int printf(const char*, ...);
typedef _Float16 Halves __attribute__((vector_size(8)));
typedef float Floats __attribute__((vector_size(16)));
typedef unsigned Words __attribute__((vector_size(16)));
void widen(const unsigned short* from, unsigned* to);
#ifdef CALLEE
__attribute__((target("f16c"))) void widen(const unsigned short* from, unsigned* to) {
  Halves halves;
  __builtin_memcpy(&halves, from, sizeof halves);
  const Words words = (Words)__builtin_convertvector(halves, Floats);
  for (int i = 0; i < 4; i++) to[i] = words[i];
}
#else
int main() {
  unsigned hash = 0;
  for (int pass = 0; pass < 2; pass++) {
    // Flushed denormals change nothing.
    if (pass) __builtin_ia32_ldmxcsr(__builtin_ia32_stmxcsr() | 0x8040);
    for (unsigned i = 0; i < 65536; i += 4) {
      unsigned short in[4];
      for (unsigned j = 0; j < 4; j++) in[j] = (unsigned short)(i + j);
      unsigned out[4];
      widen(in, out);
      for (unsigned v : out) hash = hash * 31 + v;
    }
    printf("%08x\n", hash);
  }
  const unsigned short some[4] = {0x0001, 0x83ff, 0x7c00, 0xfc01};
  unsigned out[4];
  widen(some, out);
  printf("%08x %08x %08x %08x\n", out[0], out[1], out[2], out[3]);
}
#endif
