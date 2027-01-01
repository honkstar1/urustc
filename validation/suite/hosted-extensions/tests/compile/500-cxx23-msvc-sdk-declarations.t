// Windows SDK shapes: C++20 shift of a negative value, a class in Microsoft's anonymous union, a fixed enum's elaborated typedef, __annotation.
#define MASK(bits, base) ((~((~0) << bits)) << (base))
enum Transfer { Shift = 27, Mask = MASK(5, Shift), Low = ~((~0) << 5) };
static_assert(Low == 31 && Mask == static_cast<int>(0xF8000000u));

namespace N {
typedef enum Change : int Change;
enum Change : int { Reset = 3 };
}
static_assert(N::Reset == 3 && sizeof(N::Change) == 4);

struct Proxy {
	union {
		struct Config { int a; int b; } config;
		struct Script { int c; } script;
	};
};
static_assert(sizeof(Proxy) == 8);

void note() { __annotation(L"kind", L"name"); }

int main() { return 0; }
