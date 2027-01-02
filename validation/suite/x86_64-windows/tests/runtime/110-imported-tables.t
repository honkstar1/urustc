// Tables that name what another image exports: functions, elements and members,
// next to constants. They are filled in before the initializers that
// read them, and a function has the one address that
// the other image gives it. The callee half stands for the other image.
extern "C" int printf(const char*, ...);
struct Pair { int a, b; };
typedef int F(int);
#ifdef CALLEE
int real_twice(int x) { return 2 * x; }
int real_thrice(int x) { return 3 * x; }
int real_numbers[4] = { 10, 11, 12, 13 };
Pair real_pair = { 20, 21 };
extern "C" { F* twice_at = real_twice; F* thrice_at = real_thrice; int* numbers_at = real_numbers; Pair* pair_at = &real_pair; }
#pragma comment(linker, "/alternatename:__imp_?twice@@YAHH@Z=twice_at")
#pragma comment(linker, "/alternatename:__imp_thrice=thrice_at")
#pragma comment(linker, "/alternatename:__imp_?numbers@@3PAHA=numbers_at")
#pragma comment(linker, "/alternatename:__imp_?pair@@3UPair@@A=pair_at")
F* address_of_twice() { return real_twice; }
#else
__declspec(dllimport) int twice(int);
extern "C" __declspec(dllimport) int thrice(int);
extern __declspec(dllimport) int numbers[4];
extern __declspec(dllimport) Pair pair;
F* address_of_twice();
struct Row { const char* name; F* call; const int* at; int more; };
struct Count { int rows; Count(); };
extern const Row rows[];
extern const Row rows[] = { { "twice", &twice, &numbers[1], 1 }, { "thrice", thrice, &pair.b, 2 }, { "none", nullptr, nullptr, 3 } };
F* single = &twice;
int* ends[2][2] = { { numbers, numbers + 4 }, { nullptr, &pair.a } };
Count::Count() : rows(0) { for (const Row& row : ::rows) rows += row.call ? row.call(row.more) : 100; }
int early = rows[0].call(*rows[0].at) + single(1);
Count counted;
F* chosen(int i) { static F* const table[] = { &thrice, nullptr, &twice }; return table[i]; }
namespace { struct Hidden { F* f; int n; } hidden = { thrice, 7 }; }
int main()
{
	printf("%d %d\n", early, counted.rows);
	for (const Row& row : rows) printf("%s %d %d\n", row.name, row.call ? row.call(*row.at) : -1, row.more);
	printf("%d %d %d\n", single == address_of_twice(), rows[0].call == single, chosen(2) == single);
	printf("%d %d %d\n", (int)(ends[0][1] - ends[0][0]), ends[1][0] == nullptr, *ends[1][1]);
	printf("%d %d %d\n", chosen(0)(5), chosen(1) == nullptr, hidden.f(hidden.n));
	single = chosen(0);
	printf("%d\n", single(2));
	return 0;
}
#endif
