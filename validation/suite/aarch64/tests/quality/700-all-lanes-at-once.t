// Loops that keep one result of all numbers, whose lanes are put together at
// the end: ADDV, SMAXV, SMINV, UMAXV and UMINV read all lanes of a register in
// one instruction, for lanes of 8, 16 and 32 bits. Without them each half is
// moved and added, twice to four times. There is none for OR, which takes EXT
// and REV64 to bring the other half down. For lanes of 64 bits CMGT finds the
// greater number, and BSL, BIT or BIF takes it. In `pairs` no value goes on to
// the next round, and the whole of both numbers decides there, too.
extern "C" {
unsigned char most_u8(const unsigned char* p, int n) { unsigned char m = 3; for (int i = 0; i < n; ++i) m = p[i] > m ? p[i] : m; return m; }
signed char most_s8(const signed char* p, int n) { signed char m = -100; for (int i = 0; i < n; ++i) m = p[i] > m ? p[i] : m; return m; }
unsigned short least_u16(const unsigned short* p, int n) { unsigned short m = 60000; for (int i = 0; i < n; ++i) m = p[i] < m ? p[i] : m; return m; }
short least_s16(const short* p, int n) { short m = 20000; for (int i = 0; i < n; ++i) m = p[i] < m ? p[i] : m; return m; }
unsigned most_u32(const unsigned* p, int n) { unsigned m = 3; for (int i = 0; i < n; ++i) m = p[i] > m ? p[i] : m; return m; }
int least_s32(const int* p, int n) { int m = 2000000000; for (int i = 0; i < n; ++i) m = p[i] < m ? p[i] : m; return m; }
long long most_s64(const long long* p, int n) { long long m = -3; for (int i = 0; i < n; ++i) m = p[i] > m ? p[i] : m; return m; }
unsigned char sum_8(const unsigned char* p, int n) { unsigned char s = 9; for (int i = 0; i < n; ++i) s += p[i]; return s; }
unsigned short sum_16(const unsigned short* p, int n) { unsigned short s = 9; for (int i = 0; i < n; ++i) s += p[i]; return s; }
void pairs(long long* d, const long long* a, const long long* b, int n) { for (int i = 0; i < n; ++i) d[i] = a[i] > b[i] ? a[i] : b[i]; }
unsigned char any_8(const unsigned char* p, int n) { unsigned char s = 0; for (int i = 0; i < n; ++i) s |= p[i]; return s; }
}
