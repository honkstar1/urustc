// A function has no exception tables where nothing that it calls throws.
extern "C" int printf(const char *, ...) noexcept;
struct Part
{
	int v;
	Part(int v) noexcept;
	~Part();
};
struct Whole
{
	Part a, b;
	Part list[2];
	Whole() noexcept;
	~Whole();
};
int plain(int) noexcept;
void note(int) noexcept;
int sum(int) noexcept;
#ifdef CALLEE
Part::Part(int v) noexcept : v(v) { note(v); }
Part::~Part() { }
Whole::Whole() noexcept : a(1), b(2), list{3, 4} { }
Whole::~Whole() { note(plain(a.v)), note(plain(list[1].v)); }
int plain(int v) noexcept { return v * 2; }
int sum(int n) noexcept
{
	Part first(n);
	int total = plain(first.v);
	for (int i = 0; i < 3; i++)
	{
		Part each(i);
		if (i == 1)
			continue;
		total += plain(each.v);
	}
	try
	{
		total += plain(1);
	}
	catch (...)
	{
		total = 0;
	}
	return total;
}
#else
void note(int v) noexcept { printf("%d\n", v); }
int main()
{
	{
		Whole whole;
	}
	printf("%d\n", sum(5));
}
#endif
