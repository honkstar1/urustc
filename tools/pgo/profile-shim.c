// What clang's MSVC profile runtime takes from MSVC's CRT, for linking it with the windows-gnu toolchain.
// Only the instrumented training build links this.
typedef unsigned long long u64;
typedef __builtin_ms_va_list list;
int vfprintf(void *, const char *, list);
int _vsnprintf(char *, u64, const char *, list);
u64 __security_cookie = 0x2B992DDFA232ULL;
void __security_check_cookie(u64 cookie) { (void)cookie; }
int __stdio_common_vfprintf(u64 options, void *file, const char *format, void *locale, list args) {
    return vfprintf(file, format, args);
}
int __stdio_common_vsprintf(u64 options, char *buffer, u64 count, const char *format, void *locale, list args) {
    int n = _vsnprintf(buffer, count, format, args);
    if (buffer && count) buffer[count - 1] = 0;
    return n;
}
