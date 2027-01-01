//! What the compiler of the Microsoft environment declares by itself, and the
//! instructions of those intrinsics that are a sequence of them. A new intrinsic
//! needs its declaration here, and a row of `MICROSOFT` unless the library has
//! it or `instruction_lowering` makes it.
use super::instruction_table_h::{Sequence, s};

/// The intrinsic functions that need no header. C and C++ both read them, so
/// an empty parameter list is `void`.
pub const INTRINSICS: &[u8] = b"\
char _InterlockedAnd8(char volatile*, char);\n\
short _InterlockedAnd16(short volatile*, short);\n\
long _InterlockedAnd(long volatile*, long);\n\
__int64 _InterlockedAnd64(__int64 volatile*, __int64);\n\
char _InterlockedOr8(char volatile*, char);\n\
short _InterlockedOr16(short volatile*, short);\n\
long _InterlockedOr(long volatile*, long);\n\
__int64 _InterlockedOr64(__int64 volatile*, __int64);\n\
char _InterlockedXor8(char volatile*, char);\n\
short _InterlockedXor16(short volatile*, short);\n\
long _InterlockedXor(long volatile*, long);\n\
__int64 _InterlockedXor64(__int64 volatile*, __int64);\n\
char _InterlockedExchange8(char volatile*, char);\n\
short _InterlockedExchange16(short volatile*, short);\n\
long _InterlockedExchange(long volatile*, long);\n\
__int64 _InterlockedExchange64(__int64 volatile*, __int64);\n\
char _InterlockedExchangeAdd8(char volatile*, char);\n\
short _InterlockedExchangeAdd16(short volatile*, short);\n\
long _InterlockedExchangeAdd(long volatile*, long);\n\
__int64 _InterlockedExchangeAdd64(__int64 volatile*, __int64);\n\
char _InterlockedExchangeSub8(char volatile*, char);\n\
short _InterlockedExchangeSub16(short volatile*, short);\n\
long _InterlockedExchangeSub(long volatile*, long);\n\
__int64 _InterlockedExchangeSub64(__int64 volatile*, __int64);\n\
short _InterlockedIncrement16(short volatile*);\n\
long _InterlockedIncrement(long volatile*);\n\
__int64 _InterlockedIncrement64(__int64 volatile*);\n\
short _InterlockedDecrement16(short volatile*);\n\
long _InterlockedDecrement(long volatile*);\n\
__int64 _InterlockedDecrement64(__int64 volatile*);\n\
char _InterlockedCompareExchange8(char volatile*, char, char);\n\
short _InterlockedCompareExchange16(short volatile*, short, short);\n\
long _InterlockedCompareExchange(long volatile*, long, long);\n\
__int64 _InterlockedCompareExchange64(__int64 volatile*, __int64, __int64);\n\
unsigned char _InterlockedCompareExchange128(__int64 volatile*, __int64, __int64, __int64*);\n\
void* _InterlockedCompareExchangePointer(void* volatile*, void*, void*);\n\
void* _InterlockedExchangePointer(void* volatile*, void*);\n\
unsigned char _bittest(long const*, long);\n\
unsigned char _bittestandcomplement(long*, long);\n\
unsigned char _bittestandreset(long*, long);\n\
unsigned char _bittestandset(long*, long);\n\
unsigned char _bittest64(__int64 const*, __int64);\n\
unsigned char _bittestandcomplement64(__int64*, __int64);\n\
unsigned char _bittestandreset64(__int64*, __int64);\n\
unsigned char _bittestandset64(__int64*, __int64);\n\
unsigned char _interlockedbittestandreset(long volatile*, long);\n\
unsigned char _interlockedbittestandset(long volatile*, long);\n\
unsigned char _interlockedbittestandreset64(__int64 volatile*, __int64);\n\
unsigned char _interlockedbittestandset64(__int64 volatile*, __int64);\n\
unsigned char _BitScanForward(unsigned long*, unsigned long);\n\
unsigned char _BitScanReverse(unsigned long*, unsigned long);\n\
unsigned char _BitScanForward64(unsigned long*, unsigned __int64);\n\
unsigned char _BitScanReverse64(unsigned long*, unsigned __int64);\n\
void __debugbreak(void);\n\
void __fastfail(unsigned int);\n\
void* _ReturnAddress(void);\n\
void* _AddressOfReturnAddress(void);\n\
void* _alloca(unsigned __int64);\n\
int _abnormal_termination(void);\n\
void _ReadWriteBarrier(void);\n\
void _ReadBarrier(void);\n\
void _WriteBarrier(void);\n\
unsigned char _rotl8(unsigned char, unsigned char);\n\
unsigned short _rotl16(unsigned short, unsigned char);\n\
unsigned int _rotl(unsigned int, int);\n\
unsigned long _lrotl(unsigned long, int);\n\
unsigned __int64 _rotl64(unsigned __int64, int);\n\
unsigned char _rotr8(unsigned char, unsigned char);\n\
unsigned short _rotr16(unsigned short, unsigned char);\n\
unsigned int _rotr(unsigned int, int);\n\
unsigned long _lrotr(unsigned long, int);\n\
unsigned __int64 _rotr64(unsigned __int64, int);\n\
unsigned short __lzcnt16(unsigned short);\n\
unsigned int __lzcnt(unsigned int);\n\
unsigned __int64 __lzcnt64(unsigned __int64);\n\
unsigned short __popcnt16(unsigned short);\n\
unsigned int __popcnt(unsigned int);\n\
unsigned __int64 __popcnt64(unsigned __int64);\n\
char __iso_volatile_load8(char const volatile*);\n\
short __iso_volatile_load16(short const volatile*);\n\
int __iso_volatile_load32(int const volatile*);\n\
__int64 __iso_volatile_load64(__int64 const volatile*);\n\
void __iso_volatile_store8(char volatile*, char);\n\
void __iso_volatile_store16(short volatile*, short);\n\
void __iso_volatile_store32(int volatile*, int);\n\
void __iso_volatile_store64(__int64 volatile*, __int64);\n\
void _mm_prefetch(char const*, int);\n\
unsigned __int64 __rdtsc(void);\n\
unsigned __int64 _umul128(unsigned __int64, unsigned __int64, unsigned __int64*);\n\
__int64 _mul128(__int64, __int64, __int64*);\n\
unsigned __int64 __umulh(unsigned __int64, unsigned __int64);\n\
__int64 __mulh(__int64, __int64);\n\
__int64 __emul(int, int);\n\
unsigned __int64 __emulu(unsigned int, unsigned int);\n\
unsigned __int64 __shiftleft128(unsigned __int64, unsigned __int64, unsigned char);\n\
unsigned __int64 __shiftright128(unsigned __int64, unsigned __int64, unsigned char);\n\
unsigned char __readgsbyte(unsigned long);\n\
unsigned short __readgsword(unsigned long);\n\
unsigned long __readgsdword(unsigned long);\n\
unsigned __int64 __readgsqword(unsigned long);\n\
void __stosb(unsigned char*, unsigned char, unsigned __int64);\n\
void __cpuid(int*, int);\n\
void __cpuidex(int*, int, int);\n\
unsigned __int64 _xgetbv(unsigned int);\n\
void __ud2(void);\n\
void __int2c(void);\n\
void __faststorefence(void);\n\
void _mm_pause(void);\n\
void _mm_mfence(void);\n\
void _mm_lfence(void);\n\
void _mm_sfence(void);\n\
unsigned int _mm_getcsr(void);\n\
void _mm_setcsr(unsigned int);\n\
void __nop(void);\n\
unsigned short _byteswap_ushort(unsigned short);\n\
unsigned long _byteswap_ulong(unsigned long);\n\
unsigned __int64 _byteswap_uint64(unsigned __int64);\n\
unsigned __int64 __ll_lshift(unsigned __int64, int);\n\
__int64 __ll_rshift(__int64, int);\n\
unsigned __int64 __ull_rshift(unsigned __int64, int);\n\
void __writegsbyte(unsigned long, unsigned char);\n\
void __addgsbyte(unsigned long, unsigned char);\n\
void __incgsbyte(unsigned long);\n\
void __writegsword(unsigned long, unsigned short);\n\
void __addgsword(unsigned long, unsigned short);\n\
void __incgsword(unsigned long);\n\
void __writegsdword(unsigned long, unsigned long);\n\
void __addgsdword(unsigned long, unsigned long);\n\
void __incgsdword(unsigned long);\n\
void __writegsqword(unsigned long, unsigned __int64);\n\
void __addgsqword(unsigned long, unsigned __int64);\n\
void __incgsqword(unsigned long);\n\
void __movsb(unsigned char*, unsigned char const*, unsigned __int64);\n\
void __stosw(unsigned short*, unsigned short, unsigned __int64);\n\
void __movsw(unsigned short*, unsigned short const*, unsigned __int64);\n\
void __stosd(unsigned long*, unsigned long, unsigned __int64);\n\
void __movsd(unsigned long*, unsigned long const*, unsigned __int64);\n\
void __stosq(unsigned __int64*, unsigned __int64, unsigned __int64);\n\
void __movsq(unsigned __int64*, unsigned __int64 const*, unsigned __int64);\n\
unsigned __int64 __rdtscp(unsigned int*);\n\
void _xsetbv(unsigned int, unsigned __int64);\n\
unsigned __int64 _udiv128(unsigned __int64, unsigned __int64, unsigned __int64, unsigned __int64*);\n\
__int64 _div128(__int64, __int64, __int64, __int64*);\n\
unsigned int _udiv64(unsigned __int64, unsigned int, unsigned int*);\n\
int _div64(__int64, int, int*);\n\
unsigned long _exception_code(void);\n\
void* _exception_info(void);\n\
";

/// The string builtins the constant paths of `char_traits` call. Their bodies
/// are the constant evaluation (C++14); `wchar_t` holds 16 bits here.
pub const CONSTANT_STRINGS: &[u8] = b"\
constexpr unsigned __int64 __builtin_wcslen(wchar_t const* s) {\n\
  unsigned __int64 n = 0; while (s[n]) ++n; return n; }\n\
constexpr int __builtin_wmemcmp(wchar_t const* a, wchar_t const* b, unsigned __int64 n) {\n\
  for (; n; --n, ++a, ++b) if (*a != *b) return *a < *b ? -1 : 1;\n\
  return 0; }\n\
constexpr int __builtin_wcscmp(wchar_t const* a, wchar_t const* b) {\n\
  for (; *a && *a == *b; ++a, ++b) ;\n\
  return *a == *b ? 0 : *a < *b ? -1 : 1; }\n\
constexpr int __builtin_wcsncmp(wchar_t const* a, wchar_t const* b, unsigned __int64 n) {\n\
  for (; n; --n, ++a, ++b) { if (*a != *b) return *a < *b ? -1 : 1; if (!*a) break; }\n\
  return 0; }\n\
constexpr wchar_t* __builtin_wmemchr(wchar_t const* s, wchar_t c, unsigned __int64 n) {\n\
  for (; n; --n, ++s) if (*s == c) return const_cast<wchar_t*>(s);\n\
  return nullptr; }\n\
constexpr wchar_t* __builtin_wcschr(wchar_t const* s, wchar_t c) {\n\
  for (; *s != c; ++s) if (!*s) return nullptr;\n\
  return const_cast<wchar_t*>(s); }\n\
constexpr char* __builtin_char_memchr(char const* s, int c, unsigned __int64 n) {\n\
  for (; n; --n, ++s) if (*s == static_cast<char>(c)) return const_cast<char*>(s);\n\
  return nullptr; }\n\
";

// `__uuidof` takes a type or an expression and is an lvalue, one object for each
// type; the check needs no value of it.
pub const UUIDOF_DECLARATIONS: &[u8] =
    b"struct _GUID;\ntemplate<class, class> extern const _GUID __uuidof_object;\n";

// The second argument tells the literal `0`, whose GUID is all zeros, from the
// type `int`. The parentheses keep its comma out of the arguments of a macro
// around it.
pub const UUIDOF_MACROS: &[u8] = b"#define __uuidof(...) __uuidof_of(__VA_ARGS__)\n#define __uuidof_of(...) (::__uuidof_object<__typeof__(__VA_ARGS__), char[1 + (sizeof(#__VA_ARGS__) == 2 && #__VA_ARGS__[0] == '0')]>)\n#define _uuidof(...) __uuidof(__VA_ARGS__)\n";

pub static MICROSOFT: &[Sequence] = &[
    s(
        "_BitScanForward",
        "",
        "cd",
        "a",
        "bsfl %edx,%eax\njz 1f\nmovl %eax,(%rcx)\n1:\nsetne %al",
        "memory",
    ),
    s(
        "_BitScanForward64",
        "",
        "cd",
        "a",
        "bsfq %rdx,%rax\njz 1f\nmovl %eax,(%rcx)\n1:\nsetne %al",
        "memory",
    ),
    s(
        "_BitScanReverse",
        "",
        "cd",
        "a",
        "bsrl %edx,%eax\njz 1f\nmovl %eax,(%rcx)\n1:\nsetne %al",
        "memory",
    ),
    s(
        "_BitScanReverse64",
        "",
        "cd",
        "a",
        "bsrq %rdx,%rax\njz 1f\nmovl %eax,(%rcx)\n1:\nsetne %al",
        "memory",
    ),
    s(
        "_InterlockedAnd",
        "",
        "cd",
        "a",
        "movl (%rcx),%eax\n1:\nmov %rax,%r8\nandl %edx,%r8d\nlock cmpxchgl %r8d,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedAnd16",
        "",
        "cd",
        "a",
        "movw (%rcx),%ax\n1:\nmov %rax,%r8\nandw %dx,%r8w\nlock cmpxchgw %r8w,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedAnd64",
        "",
        "cd",
        "a",
        "movq (%rcx),%rax\n1:\nmov %rax,%r8\nandq %rdx,%r8\nlock cmpxchgq %r8,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedAnd8",
        "",
        "cd",
        "a",
        "movb (%rcx),%al\n1:\nmov %rax,%r8\nandb %dl,%r8b\nlock cmpxchgb %r8b,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedCompareExchange",
        "",
        "cd8",
        "a",
        "mov %r8,%rax\nlock cmpxchgl %edx,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedCompareExchange128",
        "",
        "8901",
        "a",
        "mov %r10,%rbx\nmov %r9,%rcx\nmovq (%r11),%rax\nmovq 8(%r11),%rdx\nlock cmpxchg16b (%r8)\nmovq %rax,(%r11)\nmovq %rdx,8(%r11)\nsete %al\nmovzbl %al,%eax",
        "rbx,rcx,rdx,memory",
    ),
    s(
        "_InterlockedCompareExchange16",
        "",
        "cd8",
        "a",
        "mov %r8,%rax\nlock cmpxchgw %dx,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedCompareExchange64",
        "",
        "cd8",
        "a",
        "mov %r8,%rax\nlock cmpxchgq %rdx,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedCompareExchange8",
        "",
        "cd8",
        "a",
        "mov %r8,%rax\nlock cmpxchgb %dl,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedCompareExchangePointer",
        "",
        "cd8",
        "a",
        "mov %r8,%rax\nlock cmpxchgq %rdx,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedDecrement",
        "",
        "c",
        "a",
        "movl $-1,%eax\nlock xaddl %eax,(%rcx)\naddl $-1,%eax",
        "memory",
    ),
    s(
        "_InterlockedDecrement16",
        "",
        "c",
        "a",
        "movw $-1,%ax\nlock xaddw %ax,(%rcx)\naddw $-1,%ax",
        "memory",
    ),
    s(
        "_InterlockedDecrement64",
        "",
        "c",
        "a",
        "movq $-1,%rax\nlock xaddq %rax,(%rcx)\naddq $-1,%rax",
        "memory",
    ),
    s(
        "_InterlockedExchange",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nxchgl %eax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchange16",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nxchgw %ax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchange64",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nxchgq %rax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchange8",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nxchgb %al,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchangeAdd",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nlock xaddl %eax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchangeAdd16",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nlock xaddw %ax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchangeAdd64",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nlock xaddq %rax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchangeAdd8",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nlock xaddb %al,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchangePointer",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nxchgq %rax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchangeSub",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nnegl %eax\nlock xaddl %eax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchangeSub16",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nnegw %ax\nlock xaddw %ax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchangeSub64",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nnegq %rax\nlock xaddq %rax,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedExchangeSub8",
        "",
        "cd",
        "a",
        "mov %rdx,%rax\nnegb %al\nlock xaddb %al,(%rcx)",
        "memory",
    ),
    s(
        "_InterlockedIncrement",
        "",
        "c",
        "a",
        "movl $1,%eax\nlock xaddl %eax,(%rcx)\naddl $1,%eax",
        "memory",
    ),
    s(
        "_InterlockedIncrement16",
        "",
        "c",
        "a",
        "movw $1,%ax\nlock xaddw %ax,(%rcx)\naddw $1,%ax",
        "memory",
    ),
    s(
        "_InterlockedIncrement64",
        "",
        "c",
        "a",
        "movq $1,%rax\nlock xaddq %rax,(%rcx)\naddq $1,%rax",
        "memory",
    ),
    s(
        "_InterlockedOr",
        "",
        "cd",
        "a",
        "movl (%rcx),%eax\n1:\nmov %rax,%r8\norl %edx,%r8d\nlock cmpxchgl %r8d,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedOr16",
        "",
        "cd",
        "a",
        "movw (%rcx),%ax\n1:\nmov %rax,%r8\norw %dx,%r8w\nlock cmpxchgw %r8w,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedOr64",
        "",
        "cd",
        "a",
        "movq (%rcx),%rax\n1:\nmov %rax,%r8\norq %rdx,%r8\nlock cmpxchgq %r8,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedOr8",
        "",
        "cd",
        "a",
        "movb (%rcx),%al\n1:\nmov %rax,%r8\norb %dl,%r8b\nlock cmpxchgb %r8b,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedXor",
        "",
        "cd",
        "a",
        "movl (%rcx),%eax\n1:\nmov %rax,%r8\nxorl %edx,%r8d\nlock cmpxchgl %r8d,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedXor16",
        "",
        "cd",
        "a",
        "movw (%rcx),%ax\n1:\nmov %rax,%r8\nxorw %dx,%r8w\nlock cmpxchgw %r8w,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedXor64",
        "",
        "cd",
        "a",
        "movq (%rcx),%rax\n1:\nmov %rax,%r8\nxorq %rdx,%r8\nlock cmpxchgq %r8,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s(
        "_InterlockedXor8",
        "",
        "cd",
        "a",
        "movb (%rcx),%al\n1:\nmov %rax,%r8\nxorb %dl,%r8b\nlock cmpxchgb %r8b,(%rcx)\njne 1b",
        "r8,memory",
    ),
    s("_ReadBarrier", "", "", "", "", "memory"),
    s("_ReadWriteBarrier", "", "", "", "", "memory"),
    s("_WriteBarrier", "", "", "", "", "memory"),
    s(
        "__addgsbyte",
        "",
        "cd",
        "",
        "mov %ecx,%eax\naddb %dl,%gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__addgsdword",
        "",
        "cd",
        "",
        "mov %ecx,%eax\naddl %edx,%gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__addgsqword",
        "",
        "cd",
        "",
        "mov %ecx,%eax\naddq %rdx,%gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__addgsword",
        "",
        "cd",
        "",
        "mov %ecx,%eax\naddw %dx,%gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__cpuid",
        "",
        "89",
        "",
        "movl %r9d,%eax\nxorl %ecx,%ecx\ncpuid\nmovl %eax,(%r8)\nmovl %ebx,4(%r8)\nmovl %ecx,8(%r8)\nmovl %edx,12(%r8)",
        "rax,rbx,rcx,rdx,memory",
    ),
    s(
        "__cpuidex",
        "",
        "890",
        "",
        "movl %r9d,%eax\nmovl %r10d,%ecx\ncpuid\nmovl %eax,(%r8)\nmovl %ebx,4(%r8)\nmovl %ecx,8(%r8)\nmovl %edx,12(%r8)",
        "rax,rbx,rcx,rdx,memory",
    ),
    s("__debugbreak", "", "", "", "int3", "memory"),
    s(
        "__emul",
        "",
        "a9",
        "a",
        "imull %r9d\nshlq $32,%rdx\nmovl %eax,%eax\norq %rdx,%rax",
        "rdx",
    ),
    s(
        "__emulu",
        "",
        "a9",
        "a",
        "mull %r9d\nshlq $32,%rdx\nmovl %eax,%eax\norq %rdx,%rax",
        "rdx",
    ),
    s("__fastfail", "", "c", "", "int $0x29", "memory"),
    s(
        "__faststorefence",
        "",
        "",
        "",
        "lock orl $0,(%rsp)",
        "memory",
    ),
    s(
        "__incgsbyte",
        "",
        "c",
        "",
        "mov %ecx,%eax\nincb %gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__incgsdword",
        "",
        "c",
        "",
        "mov %ecx,%eax\nincl %gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__incgsqword",
        "",
        "c",
        "",
        "mov %ecx,%eax\nincq %gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__incgsword",
        "",
        "c",
        "",
        "mov %ecx,%eax\nincw %gs:(%rax)",
        "rax,memory",
    ),
    s("__int2c", "", "", "", "int $0x2c", "memory"),
    s(
        "__iso_volatile_load16",
        "",
        "c",
        "a",
        "movzwl (%rcx),%eax",
        "memory",
    ),
    s(
        "__iso_volatile_load32",
        "",
        "c",
        "a",
        "movl (%rcx),%eax",
        "memory",
    ),
    s(
        "__iso_volatile_load64",
        "",
        "c",
        "a",
        "movq (%rcx),%rax",
        "memory",
    ),
    s(
        "__iso_volatile_load8",
        "",
        "c",
        "a",
        "movzbl (%rcx),%eax",
        "memory",
    ),
    s(
        "__iso_volatile_store16",
        "",
        "cd",
        "",
        "movw %dx,(%rcx)",
        "memory",
    ),
    s(
        "__iso_volatile_store32",
        "",
        "cd",
        "",
        "movl %edx,(%rcx)",
        "memory",
    ),
    s(
        "__iso_volatile_store64",
        "",
        "cd",
        "",
        "movq %rdx,(%rcx)",
        "memory",
    ),
    s(
        "__iso_volatile_store8",
        "",
        "cd",
        "",
        "movb %dl,(%rcx)",
        "memory",
    ),
    s("__ll_lshift", "", "ac", "a", "shlq %cl,%rax", ""),
    s("__ll_rshift", "", "ac", "a", "sarq %cl,%rax", ""),
    s("__lzcnt", "", "c", "a", "lzcntl %ecx,%eax", ""),
    s("__lzcnt16", "", "c", "a", "lzcntw %cx,%ax", ""),
    s("__lzcnt64", "", "c", "a", "lzcntq %rcx,%rax", ""),
    s(
        "__movsb",
        "",
        "890",
        "",
        "mov %r8,%rdi\nmov %r9,%rsi\nmov %r10,%rcx\nrep movsb",
        "rdi,rsi,rcx,memory",
    ),
    s(
        "__movsd",
        "",
        "890",
        "",
        "mov %r8,%rdi\nmov %r9,%rsi\nmov %r10,%rcx\nrep movsl",
        "rdi,rsi,rcx,memory",
    ),
    s(
        "__movsq",
        "",
        "890",
        "",
        "mov %r8,%rdi\nmov %r9,%rsi\nmov %r10,%rcx\nrep movsq",
        "rdi,rsi,rcx,memory",
    ),
    s(
        "__movsw",
        "",
        "890",
        "",
        "mov %r8,%rdi\nmov %r9,%rsi\nmov %r10,%rcx\nrep movsw",
        "rdi,rsi,rcx,memory",
    ),
    s("__mulh", "", "a9", "a", "imulq %r9\nmovq %rdx,%rax", "rdx"),
    s("__nop", "", "", "", "nop", "memory"),
    s("__popcnt", "", "c", "a", "popcntl %ecx,%eax", ""),
    s("__popcnt16", "", "c", "a", "popcntw %cx,%ax", ""),
    s("__popcnt64", "", "c", "a", "popcntq %rcx,%rax", ""),
    s(
        "__rdtsc",
        "",
        "",
        "a",
        "rdtsc\nshlq $32,%rdx\norq %rdx,%rax",
        "rdx,memory",
    ),
    s(
        "__rdtscp",
        "",
        "8",
        "a",
        "rdtscp\nmovl %ecx,(%r8)\nshlq $32,%rdx\norq %rdx,%rax",
        "rcx,rdx,memory",
    ),
    s(
        "__readgsbyte",
        "",
        "c",
        "a",
        "mov %ecx,%eax\nmovb %gs:(%rax),%al",
        "memory",
    ),
    s(
        "__readgsdword",
        "",
        "c",
        "a",
        "mov %ecx,%eax\nmovl %gs:(%rax),%eax",
        "memory",
    ),
    s(
        "__readgsqword",
        "",
        "c",
        "a",
        "mov %ecx,%eax\nmovq %gs:(%rax),%rax",
        "memory",
    ),
    s(
        "__readgsword",
        "",
        "c",
        "a",
        "mov %ecx,%eax\nmovw %gs:(%rax),%ax",
        "memory",
    ),
    s("__shiftleft128", "", "dac", "a", "shldq %cl,%rdx,%rax", ""),
    s("__shiftright128", "", "adc", "a", "shrdq %cl,%rdx,%rax", ""),
    s(
        "__stosb",
        "",
        "8a9",
        "",
        "mov %r8,%rdi\nmov %r9,%rcx\nrep stosb",
        "rdi,rcx,memory",
    ),
    s(
        "__stosd",
        "",
        "8a9",
        "",
        "mov %r8,%rdi\nmov %r9,%rcx\nrep stosl",
        "rdi,rcx,memory",
    ),
    s(
        "__stosq",
        "",
        "8a9",
        "",
        "mov %r8,%rdi\nmov %r9,%rcx\nrep stosq",
        "rdi,rcx,memory",
    ),
    s(
        "__stosw",
        "",
        "8a9",
        "",
        "mov %r8,%rdi\nmov %r9,%rcx\nrep stosw",
        "rdi,rcx,memory",
    ),
    s("__ud2", "", "", "", "ud2", "memory"),
    s("__ull_rshift", "", "ac", "a", "shrq %cl,%rax", ""),
    s("__umulh", "", "a9", "a", "mulq %r9\nmovq %rdx,%rax", "rdx"),
    s(
        "__writegsbyte",
        "",
        "cd",
        "",
        "mov %ecx,%eax\nmovb %dl,%gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__writegsdword",
        "",
        "cd",
        "",
        "mov %ecx,%eax\nmovl %edx,%gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__writegsqword",
        "",
        "cd",
        "",
        "mov %ecx,%eax\nmovq %rdx,%gs:(%rax)",
        "rax,memory",
    ),
    s(
        "__writegsword",
        "",
        "cd",
        "",
        "mov %ecx,%eax\nmovw %dx,%gs:(%rax)",
        "rax,memory",
    ),
    s(
        "_bittest",
        "",
        "cd",
        "a",
        "btl %edx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_bittest64",
        "",
        "cd",
        "a",
        "btq %rdx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_bittestandcomplement",
        "",
        "cd",
        "a",
        "btcl %edx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_bittestandcomplement64",
        "",
        "cd",
        "a",
        "btcq %rdx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_bittestandreset",
        "",
        "cd",
        "a",
        "btrl %edx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_bittestandreset64",
        "",
        "cd",
        "a",
        "btrq %rdx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_bittestandset",
        "",
        "cd",
        "a",
        "btsl %edx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_bittestandset64",
        "",
        "cd",
        "a",
        "btsq %rdx,(%rcx)\nsetc %al",
        "memory",
    ),
    s("_byteswap_uint64", "", "a", "a", "bswapq %rax", ""),
    s("_byteswap_ulong", "", "a", "a", "bswapl %eax", ""),
    s("_byteswap_ushort", "", "a", "a", "rolw $8,%ax", ""),
    s(
        "_div128",
        "",
        "9a08",
        "a",
        "movq %r9,%rdx\nidivq %r10\nmovq %rdx,(%r8)",
        "rdx,memory",
    ),
    s(
        "_div64",
        "",
        "a98",
        "a",
        "movq %rax,%rdx\nshrq $32,%rdx\nidivl %r9d\nmovl %edx,(%r8)",
        "rdx,memory",
    ),
    s(
        "_interlockedbittestandreset",
        "",
        "cd",
        "a",
        "lock btrl %edx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_interlockedbittestandreset64",
        "",
        "cd",
        "a",
        "lock btrq %rdx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_interlockedbittestandset",
        "",
        "cd",
        "a",
        "lock btsl %edx,(%rcx)\nsetc %al",
        "memory",
    ),
    s(
        "_interlockedbittestandset64",
        "",
        "cd",
        "a",
        "lock btsq %rdx,(%rcx)\nsetc %al",
        "memory",
    ),
    s("_lrotl", "", "ac", "a", "roll %cl,%eax", ""),
    s("_lrotr", "", "ac", "a", "rorl %cl,%eax", ""),
    s(
        "_mm_getcsr",
        "",
        "",
        "a",
        "pushq $0\nstmxcsr (%rsp)\npopq %rax",
        "memory",
    ),
    s("_mm_lfence", "", "", "", "lfence", "memory"),
    s("_mm_mfence", "", "", "", "mfence", "memory"),
    s("_mm_pause", "", "", "", "pause", "memory"),
    s(
        "_mm_setcsr",
        "",
        "c",
        "",
        "pushq %rcx\nldmxcsr (%rsp)\naddq $8,%rsp",
        "memory",
    ),
    s("_mm_sfence", "", "", "", "sfence", "memory"),
    s(
        "_mul128",
        "",
        "a98",
        "a",
        "imulq %r9\nmovq %rdx,(%r8)",
        "rdx,memory",
    ),
    s("_rotl", "", "ac", "a", "roll %cl,%eax", ""),
    s("_rotl16", "", "ac", "a", "rolw %cl,%ax", ""),
    s("_rotl64", "", "ac", "a", "rolq %cl,%rax", ""),
    s("_rotl8", "", "ac", "a", "rolb %cl,%al", ""),
    s("_rotr", "", "ac", "a", "rorl %cl,%eax", ""),
    s("_rotr16", "", "ac", "a", "rorw %cl,%ax", ""),
    s("_rotr64", "", "ac", "a", "rorq %cl,%rax", ""),
    s("_rotr8", "", "ac", "a", "rorb %cl,%al", ""),
    s(
        "_udiv128",
        "",
        "9a08",
        "a",
        "movq %r9,%rdx\ndivq %r10\nmovq %rdx,(%r8)",
        "rdx,memory",
    ),
    s(
        "_udiv64",
        "",
        "a98",
        "a",
        "movq %rax,%rdx\nshrq $32,%rdx\ndivl %r9d\nmovl %edx,(%r8)",
        "rdx,memory",
    ),
    s(
        "_umul128",
        "",
        "a98",
        "a",
        "mulq %r9\nmovq %rdx,(%r8)",
        "rdx,memory",
    ),
    s(
        "_xgetbv",
        "",
        "c",
        "a",
        "xgetbv\nshlq $32,%rdx\norq %rdx,%rax",
        "rdx,memory",
    ),
    s(
        "_xsetbv",
        "",
        "ca",
        "",
        "mov %rax,%rdx\nshrq $32,%rdx\nxsetbv",
        "rdx,memory",
    ),
];
