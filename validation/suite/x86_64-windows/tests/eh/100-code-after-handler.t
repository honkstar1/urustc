// A cleanup region in code that is reached only after a C++ handler.
extern "C" int printf(const char*, ...);
#ifdef CALLEE
void maybe(int v);
struct D { int* p; ~D() { *p += 100; } };
extern "C" void run(int v, int* n)
{
	try { maybe(v); return; }
	catch (...) { *n += 1; }
	D d{n};
	maybe(0);
}
#else
void maybe(int v) { if (v) throw v; }
extern "C" void run(int v, int* n);
int main()
{
	int a = 0, b = 0;
	run(0, &a);
	run(1, &b);
	printf("%d %d\n", a, b);
	return 0;
}
#endif
