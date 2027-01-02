// Sums of numbers that are narrower than the sum. UADALP and SADALP add each two
// neighbors of a register to a lane of twice their width, and take the place of
// two extensions and two additions; UADDLP and SADDLP begin where a sum needs two
// such steps. `above` counts in 64 bits what it tests in 32: one UADALP adds the
// ones of four tests to the two halves of the count.
extern "C" {
unsigned sum_u16(const unsigned short* p, int n) { unsigned s = 5; for (int i = 0; i < n; ++i) s += p[i]; return s; }
int sum_s16(const short* p, int n) { int s = 5; for (int i = 0; i < n; ++i) s += p[i]; return s; }
long long sum_s16_wide(const short* p, int n) { long long s = 5; for (int i = 0; i < n; ++i) s += p[i]; return s; }
unsigned long long sum_u32(const unsigned* p, int n) { unsigned long long s = 5; for (int i = 0; i < n; ++i) s += p[i]; return s; }
long long sum_s32(const int* p, int n) { long long s = 5; for (int i = 0; i < n; ++i) s += p[i]; return s; }
long long above(const unsigned* p, int n, unsigned k) { long long c = 0; for (int i = 0; i < n; ++i) c += p[i] > k; return c; }
}
