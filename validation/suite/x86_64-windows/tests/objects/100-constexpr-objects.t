// The value of a constexpr object of class type, and what a consteval function
// returns, is in the object file. Nothing computes it again.
extern "C" int printf(const char *, ...);
struct Result
{
	int status, at;
};
struct Mixed
{
	const char *text;
	short list[3];
	unsigned low : 3, high : 9;
	double number;
	mutable int count;
};
struct alignas(32) Wide
{
	char c;
};
union Either
{
	int i;
	float f;
};
struct Empty
{
};
int show(const Result &);
int show(const Mixed &);
int show(const Wide &);
int show(const Either &);
int show(const Empty &);
int run(int);
#ifdef CALLEE
constexpr Result unneeded_check(const char *format, int wanted)
{
	int found = 0, at = 0;
	for (; format[at]; at++)
		found += format[at] == '%';
	return {found - wanted, found == wanted ? 0 : at};
}
constexpr Mixed unneeded_mixed(int n) { return {"text", {1, short(n), 3}, 5, 300, n / 2.0, n}; }
constexpr Wide unneeded_wide(char c) { return {c}; }
constexpr Either unneeded_either(float f) { return {.f = f}; }
constexpr Empty unneeded_empty() { return {}; }
void not_constant();
struct Format
{
	const char *text;
	consteval Format(const char *text, int wanted) : text(text)
	{
		if (unneeded_check(text, wanted).status)
			not_constant();
	}
};
struct Made
{
	int a, b;
	constexpr Made(int n) : a(n), b(unneeded_check("%%%", n).status) { }
};
template <class... T> int print(Format format, T... values) { return printf(format.text, values...); }
template <class T> int checked(T value)
{
	constexpr Result result = unneeded_check("%d\n", 1);
	static_assert(result.status == 0);
	constexpr Result other = unneeded_check("%d %d", sizeof(T));
	return show(result) + show(other) + value;
}
int run(int n)
{
	constexpr Mixed mixed = unneeded_mixed(7);
	mixed.count += n;
	constexpr Mixed again = unneeded_mixed(7);
	constexpr Wide wide = unneeded_wide('w');
	constexpr Either either = unneeded_either(2);
	constexpr Empty empty = unneeded_empty();
	constexpr Made made(2), zero(0);
	int total = show(mixed) + show(again) + show(wide) + show(either) + show(empty);
	print(Format("%d %d %d\n", 3), made.a, made.b, zero.b);
	print({"%d\n", 1}, n);
	switch (n)
	{
	case 1:
		constexpr Result late = unneeded_check("%", 2);
		return total + show(late);
	}
	return total + checked(n);
}
#else
void not_constant() { }
int show(const Result &r) { return printf("%d %d\n", r.status, r.at); }
int show(const Mixed &m)
{
	return printf("%s %d %d %d %u %u %g %d\n", m.text, m.list[0], m.list[1], m.list[2], m.low, m.high, m.number, m.count);
}
int show(const Wide &w) { return printf("%c %d\n", w.c, int((unsigned long long)&w % 32)); }
int show(const Either &e) { return printf("%g\n", e.f); }
int show(const Empty &) { return printf("empty\n"); }
int main()
{
	printf("%d\n", run(1));
	printf("%d\n", run(5));
}
#endif
