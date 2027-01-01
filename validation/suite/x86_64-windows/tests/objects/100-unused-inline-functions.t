// An inline function that nothing calls stays out of the object, also where the
// unit holds assembly text that names nothing. Names of sections are short.
extern "C" int printf(const char *, ...);
int shared(int);
#ifdef CALLEE
inline int unused_inline(int v) { return v * 3; }
template <class T> T unused_template(T v) { return v + unused_inline(v); }
inline int used_inline(int v) { return v + 1; }
int shared(int v)
{
	if (v == 12345)
		__asm__ volatile("int3");
	return used_inline(v);
}
#else
int main()
{
	printf("%d\n", shared(4));
}
#endif
