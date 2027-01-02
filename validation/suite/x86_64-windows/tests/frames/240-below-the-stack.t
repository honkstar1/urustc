// Windows has no red zone: an exception is delivered on the stack of the
// thread, right below its stack pointer. A function that calls nothing keeps
// its locals above it, or in the area that its caller left for it.
extern "C" int printf(const char*, ...);
unsigned few(unsigned x);
unsigned many(unsigned x);
unsigned area(unsigned a, unsigned b, unsigned c, unsigned d, unsigned e);
#ifdef CALLEE
extern "C" void __debugbreak();
unsigned few(unsigned x)
{
	volatile unsigned v[3];
	for (int i = 0; i < 3; i++) v[i] = x + i;
	__debugbreak();
	return v[0] + v[1] * 10 + v[2] * 100;
}
unsigned many(unsigned x)
{
	volatile unsigned v[40];
	for (int i = 0; i < 40; i++) v[i] = x + i;
	__debugbreak();
	unsigned sum = 0;
	for (int i = 0; i < 40; i++) sum = sum * 3 + v[i];
	return sum;
}
unsigned area(unsigned a, unsigned b, unsigned c, unsigned d, unsigned e)
{
	volatile unsigned v[4] = { d, c, b, a };
	__debugbreak();
	return v[0] + v[1] * 10 + v[2] * 100 + v[3] * 1000 + e * 10000;
}
#else
struct Pointers { void* record; unsigned char* context; };
extern "C" __declspec(dllimport) void* AddVectoredExceptionHandler(unsigned long first, long (*handler)(Pointers*));
static int delivered;
static long past_the_break(Pointers* at)
{
	// CONTEXT::Rip, of the one-byte instruction.
	++*reinterpret_cast<unsigned long long*>(at->context + 0xf8);
	delivered++;
	return -1;
}
int main()
{
	AddVectoredExceptionHandler(1, past_the_break);
	printf("%u\n", few(1));
	printf("%u\n", many(2));
	printf("%u\n", area(1, 2, 3, 4, 5));
	printf("%d\n", delivered);
	return 0;
}
#endif
