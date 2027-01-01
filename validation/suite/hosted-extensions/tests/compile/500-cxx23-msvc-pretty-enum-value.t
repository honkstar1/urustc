// The msvc target spells an enumeration's values in __PRETTY_FUNCTION__ as Clang does: no literal
// suffix, and no enumerator name for an enumeration of a class template specialization.
template<class E, E V> constexpr bool is(const char* want) {
    return __builtin_strcmp(__PRETTY_FUNCTION__, want) == 0;
}
enum class U64 : unsigned long long { a };
enum class I64 : long long { a };
enum class C8 : char { a };
enum class B : bool { a };
template<int> struct Outer { enum class In { a }; };
static_assert(is<U64, (U64)1>("bool is(const char *) [E = U64, V = (U64)1]"));
static_assert(is<I64, (I64)-1>("bool is(const char *) [E = I64, V = (I64)-1]"));
static_assert(is<C8, (C8)1>("bool is(const char *) [E = C8, V = (C8)1]"));
static_assert(is<B, (B)1>("bool is(const char *) [E = B, V = (B)1]"));
static_assert(is<U64, U64::a>("bool is(const char *) [E = U64, V = U64::a]"));
static_assert(is<Outer<3>::In, (Outer<3>::In)0>("bool is(const char *) [E = Outer<3>::In, V = (Outer<3>::In)0]"));
int main() { return 0; }
