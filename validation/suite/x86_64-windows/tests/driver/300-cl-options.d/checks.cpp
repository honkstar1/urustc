// Each CASE_ macro of the command line says what an option has to have done.
#ifdef CASE_STD17
static_assert(__cplusplus >= 201703L && __cplusplus < 202000L);
#endif
#ifdef CASE_STD20
static_assert(_MSVC_LANG == 202002L);
#endif
#ifdef CASE_STD14
static_assert(_MSVC_LANG == 201402L);
#endif
#ifdef CASE_LATEST
static_assert(_MSVC_LANG > 202002L);
#endif
#ifdef CASE_DLL
static_assert(_MT == 1 && _DLL == 1);
#endif
#ifdef CASE_EH
static_assert(__cpp_exceptions && _CPPUNWIND && __has_feature(cxx_exceptions));
#endif
#ifdef CASE_RTTI
static_assert(__cpp_rtti);
#ifdef CASE_NO_RTTI_DATA
#if defined(_CPPRTTI) || __has_feature(cxx_rtti)
#error type information without /GR
#endif
#else
static_assert(_CPPRTTI == 1 && __has_feature(cxx_rtti));
#endif
#endif
#if defined(__GXX_RTTI) || defined(__EXCEPTIONS)
#error a macro of another compiler
#endif
#ifdef CASE_SIZE
static_assert(__OPTIMIZE_SIZE__);
#endif
#ifdef CASE_DEFINE
static_assert(WORD == 5);
#endif
#ifdef CASE_J
static_assert(char(-1) > 0);
#else
static_assert(char(-1) < 0);
#endif
#ifdef CASE_STATIC
static_assert(_MT == 1);
#ifdef _DLL
#error _DLL with the static runtime
#endif
#endif
#ifdef CASE_DEBUG
static_assert(_DEBUG == 1);
#else
#ifdef _DEBUG
#error _DEBUG without a debug runtime
#endif
#endif
#ifdef CASE_NODEFAULT
static_assert(_VC_NODEFAULTLIB == 1);
#endif
#ifdef CASE_NOEH
#if defined(__cpp_exceptions) || defined(_CPPUNWIND)
#error exceptions without /EH
#endif
#endif
#ifdef CASE_O
#ifndef __OPTIMIZE__
#error no __OPTIMIZE__
#endif
#endif
#ifdef CASE_OD
#ifdef __OPTIMIZE__
#error __OPTIMIZE__ without optimization
#endif
#endif
#ifdef CASE_UNDEF
#ifdef UNDEFINED_AGAIN
#error /U did not apply
#endif
#endif
#ifdef CASE_VERSION
static_assert(_MSC_VER == 1940 && _MSC_FULL_VER == 194033100);
#else
static_assert(_MSC_VER == 1950);
#endif
int marker;
