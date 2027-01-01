// Wide-string builtins over the two-byte wchar_t of the msvc target are constant expressions.
static_assert(sizeof(wchar_t) == 2);
static_assert(__builtin_wcslen(L"abc") == 3);
static_assert(__builtin_wcslen(L"a\0bc") == 1);
static_assert(__builtin_wcscmp(L"abc", L"abd") < 0 && __builtin_wcscmp(L"b", L"a") > 0);
static_assert(__builtin_wcsncmp(L"abc", L"abd", 2) == 0);
static_assert(__builtin_wmemcmp(L"abc", L"abc", 3) == 0);
static_assert(*__builtin_wcschr(L"abc", L'b') == L'b' && __builtin_wcschr(L"abc", L'z') == nullptr);
static_assert(*__builtin_wmemchr(L"abc", L'c', 3) == L'c');
constexpr unsigned long long length(const wchar_t* s) { return __builtin_wcslen(s); }
static_assert(length(L"four") == 4);
