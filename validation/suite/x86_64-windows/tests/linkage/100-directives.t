// `#pragma comment(lib|linker)` and `detect_mismatch` in `.drectve`, macro operands and `__pragma`.
extern "C" int printf(const char*, ...);
#define KEY_VALUE "1"
#pragma detect_mismatch("drectve_key", KEY_VALUE)
extern "C" int callee_result(int);
#ifdef CALLEE
#pragma comment(lib, "user32")
__pragma(comment(lib, "advapi32.lib"))
#pragma comment(linker, "/alternatename:drectve_missing=drectve_fallback")
extern "C" __declspec(dllimport) int __stdcall IsCharAlphaA(char);
extern "C" __declspec(dllimport) int __stdcall IsTextUnicode(const void*, int, int*);
extern "C" int drectve_fallback(int x) { return x + 100; }
extern "C" int drectve_missing(int);
extern "C" int callee_result(int c) {
    int all = -1;
    IsTextUnicode("ab", 2, &all);
    return drectve_missing((IsCharAlphaA((char)c) != 0) * 10);
}
#else
int main() {
    printf("%d %d\n", callee_result('a'), callee_result('1'));
    return 0;
}
#endif
