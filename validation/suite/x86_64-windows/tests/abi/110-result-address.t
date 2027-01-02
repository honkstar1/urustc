// A function whose result is an object in memory returns the address it was
// given, whichever way it is left: after branches, after other calls, and
// where it only hands the address on to another such function.
extern "C" int printf(const char*, ...);
struct Big { int v[10]; };
struct Odd { ~Odd(); int a; Odd(int); Odd(const Odd&); };
struct Maker { int base; Big make(int n) const; Odd odd(int n) const; virtual Big again(int n); };
Big made(int n);
Big handed(int n);
Big either(int n);
Big loop(int n);
Odd one(int n);
Odd other(int n);
extern int noise;
#ifdef CALLEE
int noise;
Odd::Odd(int a) : a(a) {}
Odd::Odd(const Odd& o) : a(o.a + 1000) {}
Odd::~Odd() { noise++; }
Big made(int n) { Big b = {}; for (int i = 0; i < 10; i++) b.v[i] = n * i; return b; }
Big handed(int n) { return made(n + 1); }
Big either(int n)
{
	if (n < 0) return made(-n);
	if (n == 0) { Big b = {}; b.v[3] = 77; return b; }
	noise += n;
	return handed(n);
}
Big loop(int n)
{
	Big b = made(1);
	while (n--) { Big c = either(n - 2); for (int i = 0; i < 10; i++) b.v[i] += c.v[i]; }
	return b;
}
Odd one(int n) { return Odd(n); }
Odd other(int n) { if (n & 1) return one(n); Odd local(n * 2); noise++; return local; }
Big Maker::make(int n) const { return made(base + n); }
Odd Maker::odd(int n) const { return one(base * n); }
Big Maker::again(int n) { base++; return make(n); }
#else
static int sum(const Big& b) { int s = 0; for (int v : b.v) s = s * 2 + v; return s; }
int main()
{
	printf("%d %d\n", sum(made(3)), sum(handed(3)));
	printf("%d %d %d\n", sum(either(-4)), sum(either(0)), sum(either(5)));
	printf("%d\n", sum(loop(6)));
	printf("%d %d %d\n", one(5).a, other(7).a, other(8).a % 1000);
	Maker m; m.base = 9;
	printf("%d %d\n", sum(m.make(2)), m.odd(3).a);
	printf("%d\n", sum(m.again(1)));
	Big (*through)(int) = handed; Big (Maker::*member)(int) const = &Maker::make; Maker* p = &m;
	printf("%d %d\n", sum(through(2)), sum((p->*member)(4)));
	printf("%d\n", sum(p->again(0)));
	printf("%d\n", noise > 0);
	return 0;
}
#endif
