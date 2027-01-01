// Namespace constants that nothing uses are left out of the object, and a used
// one brings what its value names.
extern "C" int printf(const char *, ...);

inline constexpr int unneeded_inline = 5;
inline const int unneeded_const = 6;
static const int unneeded_static = 4;
inline constexpr int unneeded_table[3] = {1, 2, 3};
namespace { constexpr double unneeded_double = 1.5; }

inline int helper(int v) { return v * 7; }
template <class T> inline constexpr T scale = T(3);
inline constexpr int last = 11;
inline constexpr const int *to_last = &last;
struct Entry {
    int (*function)(int);
    const int *value;
    const int *const *indirect;
};
// A chain: the table names a function, a template's variable and a constant.
inline constexpr Entry table[2] = {{helper, &scale<int>, &to_last}, {nullptr, nullptr, nullptr}};
static constexpr const Entry *first = table;

struct Noisy {
    int id;
    constexpr Noisy(int i) : id(i) {}
    ~Noisy() { printf("~%d\n", id); }
};

#ifdef CALLEE
// These stay without a use.
extern const int external_constant = 21;
__declspec(selectany) extern const int any_constant = 22;
__declspec(dllexport) extern const int exported_constant = 23;
inline const Noisy noisy(1);
int other(int i) { return table[i].function(**table[i].indirect) + *first->value + unneeded_static; }
const int *address() { return &last; }
#else
int other(int i);
const int *address();
int main() {
    printf("%d %d\n", other(0), table[1].function == nullptr);
    printf("%d %d\n", *address(), address() == &last);
    printf("%d\n", unneeded_inline + unneeded_const);
}
#endif
