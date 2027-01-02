// The bits of an argument or a result above its type are anything: callers and
// callees pass only what the type has, and whoever needs more extends it.
extern "C" int printf(const char*, ...);
typedef signed char I8; typedef unsigned char U8; typedef short I16; typedef unsigned short U16;
enum class Small : U8 { None, Some = 200 };
int all(bool a, I8 b, U8 c, I16 d, U16 e, Small f, bool g);
bool odd(int x);
bool either(bool a, bool b);
I8 low(int x); U8 ulow(int x); I16 half(int x); U16 uhalf(int x); Small pick(int x);
int index(const int* table, U8 i, I8 j);
bool constant(int which);
long long widened(U8 a, I16 b);
#ifdef CALLEE
int all(bool a, I8 b, U8 c, I16 d, U16 e, Small f, bool g) { return a + b * 3 + c * 5 + d * 7 + e * 11 + (int)f * 13 + g * 17; }
bool odd(int x) { return x & 1; }
bool either(bool a, bool b) { return a || b; }
I8 low(int x) { return (I8)(x + 1); } U8 ulow(int x) { return (U8)(x + 1); }
I16 half(int x) { return (I16)(x * 3); } U16 uhalf(int x) { return (U16)(x * 3); }
Small pick(int x) { return x > 3 ? Small::Some : Small::None; }
int index(const int* table, U8 i, I8 j) { return table[i] * 100 + table[j + 4]; }
bool constant(int which) { if (which == 1) return true; if (which == 2) return false; return which > 10; }
long long widened(U8 a, I16 b) { return (long long)a * 1000000 + b; }
#else
volatile int big = 0x12345678;
int main()
{
	static const int table[8] = { 1, 2, 3, 4, 5, 6, 7, 8 };
	printf("%d %d\n", all(true, -1, 255, -2, 65535, Small::Some, false), all(false, 127, 0, 32767, 0, Small::None, true));
	printf("%d %d\n", all(big & 8, (I8)big, (U8)big, (I16)big, (U16)big, (Small)(big >> 4), !big), odd(big + 1));
	printf("%d %d %d\n", either(false, odd(3)), either(odd(2), false), either(true, true) + odd(7));
	printf("%d %d %d %d\n", low(127), ulow(255), half(big), uhalf(big));
	printf("%d %d\n", low(big) + half(big), ulow(big) * uhalf(big));
	printf("%d %d\n", (int)pick(4), pick(1) == Small::None);
	printf("%d %d\n", index(table, 2, -4), index(table, (U8)(big & 7), (I8)low(1)));
	printf("%d %d %d %d\n", constant(1), constant(2), constant(3), constant(11));
	printf("%lld %lld\n", widened(200, -5), widened((U8)big, (I16)(big << 1)));
	return 0;
}
#endif
