// The msvc target lays classes out by Microsoft's rules.
struct Tail { long long wide; char narrow; };
struct AfterTail : Tail { char next; };
static_assert(sizeof(AfterTail) == 24 && __builtin_offsetof(AfterTail, next) == 16,
              "a base's tail padding is not reused");

struct Units { bool a : 1; bool b : 1; int c : 3; int d : 3; unsigned char e : 4; char f; };
static_assert(sizeof(Units) == 12 && __builtin_offsetof(Units, f) == 9,
              "types of different sizes do not share a unit");

struct ZeroWidth { char a; int : 0; char b; };
static_assert(sizeof(ZeroWidth) == 2, "a zero width after no bit-field is ignored");

union Bits { int a : 3; char b; };
static_assert(sizeof(Bits) == 4, "a union holds the whole unit");

struct Table { int a; virtual void f(); };
static_assert(sizeof(Table) == 16 && __builtin_offsetof(Table, a) == 8, "vfptr first");

struct Plain { int p; };
struct Behind : Plain, Table {};
static_assert(__builtin_offsetof(Behind, p) == 16, "a base with a vfptr goes first");

struct Root { int r; };
struct Left : virtual Root { int l; };
struct Right : virtual Root { int m; };
struct Join : Left, Right { int j; };
static_assert(sizeof(Left) == 24 && __builtin_offsetof(Left, l) == 8, "vbptr");
static_assert(sizeof(Join) == 48 && __builtin_offsetof(Join, j) == 32, "shared vbase");

struct Over { virtual void f(); int x; };
struct Displaced : virtual Over { Displaced(); void f() override; int y; };
struct Still : virtual Over { void f() override; int y; };
static_assert(sizeof(Displaced) == 40 && sizeof(Still) == 32, "vtordisp");

struct Empty {};
struct Another {};
struct TwoEmpty : Empty, Another { char c; };
static_assert(sizeof(TwoEmpty) == 2 && __builtin_offsetof(TwoEmpty, c) == 1,
              "empty bases take room");

#pragma pack(push, 2)
struct Packed { char a; long long b; __declspec(align(8)) int c; };
#pragma pack(pop)
static_assert(__builtin_offsetof(Packed, b) == 2 && __builtin_offsetof(Packed, c) == 16 &&
              sizeof(Packed) == 24, "pack keeps __declspec(align)");

struct alignas(16) Over16 {};
static_assert(sizeof(Over16) == 16, "an empty aligned class");

struct Holder { [[msvc::no_unique_address]] Empty e; int x; };
struct Ignored { [[no_unique_address]] Empty e; int x; };
static_assert(sizeof(Holder) == 4 && sizeof(Ignored) == 8, "only msvc:: overlaps");

int main() { return 0; }
