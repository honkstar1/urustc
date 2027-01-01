// Checked with clang --target=x86_64-pc-windows-msvc and urc: -fsyntax-only.
template<class A, class B> struct same { static constexpr bool value = false; };
template<class A> struct same<A, A> { static constexpr bool value = true; };
#define SAME(a, ...) static_assert(same<a, __VA_ARGS__>::value)
static_assert(sizeof(long) == 4 && sizeof(void*) == 8 && sizeof(long long) == 8);
static_assert(sizeof(wchar_t) == 2 && sizeof(L'a') == 2 && sizeof(L"ab") == 6);
static_assert(sizeof(long double) == 8 && alignof(long double) == 8);
static_assert((wchar_t)-1 > 0 && (wchar_t)-1 == 65535);
SAME(decltype(L'a'), wchar_t);
SAME(decltype(L"a"), const wchar_t(&)[2]);
SAME(decltype(L"a" "b"), const wchar_t(&)[3]);
SAME(decltype(L'a' + 0), int);
SAME(decltype(sizeof 1), unsigned long long);
SAME(decltype((char*)0 - (char*)0), long long);
SAME(decltype(alignof(int)), unsigned long long);
SAME(decltype(sizeof 1), __SIZE_TYPE__);
SAME(__PTRDIFF_TYPE__, long long);
SAME(__INTPTR_TYPE__, long long);
SAME(__INT64_TYPE__, long long);
SAME(__WCHAR_TYPE__, unsigned short);
SAME(decltype(1l), long);
SAME(decltype(4294967296), long long);
SAME(decltype(0xffffffff), unsigned int);
SAME(decltype(3000000000), long long);
SAME(decltype(1ui64), unsigned long long);
static_assert(L"\xffff"[0] == 0xffff && L"\U0001F600"[0] == 0xd83d && sizeof(L"\U0001F600") == 6);
constexpr const wchar_t* text = L"h\u00e9";
static_assert(text[1] == 0xe9 && text[2] == 0);
constexpr wchar_t made[] = L"xy";
static_assert(sizeof made == 6 && made[1] == L'y');
constexpr int count(const wchar_t* s) { int n = 0; while (*s++) ++n; return n; }
static_assert(count(L"four") == 4);
template<class T> constexpr int pick(const T*) { return sizeof(T); }
static_assert(pick(L"q") == 2);
void* operator new(__SIZE_TYPE__, void*) noexcept;
constexpr auto big = 1 << 30;
static_assert(sizeof(__make_unsigned(wchar_t)) == 2);
static_assert((unsigned long)-1 == 0xffffffffu);
static_assert(__LONG_MAX__ == 2147483647L);
static_assert(__SIZEOF_WCHAR_T__ == 2 && __SIZEOF_LONG__ == 4 && __SIZEOF_POINTER__ == 8);
#if L'\xffff' < 0
#error signed
#endif
#if !defined _WIN32 || !defined _WIN64 || !defined _M_X64 || !defined _MSC_VER || defined __linux__ || defined __LP64__
#error macros
#endif
void f(int n, ...) { __builtin_va_list a; __builtin_va_start(a, n); char* p = a; (void)p; (void)__builtin_va_arg(a, int); __builtin_va_end(a); }
struct S { long a; void* b; wchar_t c; };
static_assert(sizeof(S) == 24);
enum E { e1 = 0x80000000 };
static_assert(sizeof(E) == 4);
int main() {}
