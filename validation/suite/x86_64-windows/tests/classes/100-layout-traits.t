// Layout-compatible types, pointer-interconvertible bases and
// implicit-lifetime types.
#ifdef CALLEE
enum Small : short { small };
enum Other : short { other };
enum Wide : int { wide };

struct A { int i; char c; };
struct B { const int j; char d; };
struct Derived : A {};
struct Longer { int i; char c; int k; };
struct Bits { int x : 3; int y : 5; };
struct MoreBits { int x : 3; int y : 6; };
struct Access { int i; private: char c; };
struct Nested { A a; Small s; };
struct Nested2 { B b; Other o; };
union U { int i; float f; A a; };
union V { B b; float g; int j; };
union W { int i; float f; };

struct Base {};
struct Standard : Base { int i; };
struct Second { int i; };
struct Mixed : Base, Second {};
struct Virtual : Base { virtual void f(); };
struct NotStandard : Second { int j; };

struct Aggregate { Second s; };
struct UserDestructor { ~UserDestructor() {} };
struct Constructed { Constructed(); };
struct NoTrivial { NoTrivial(); NoTrivial(const NoTrivial&); };
struct HoldsDestructor { UserDestructor d; };

extern const int answers[] = {
    __is_layout_compatible(int, const int),
    __is_layout_compatible(int, unsigned),
    __is_layout_compatible(Small, Other),
    __is_layout_compatible(Small, Wide),
    __is_layout_compatible(Small, short),
    __is_layout_compatible(A, B),
    __is_layout_compatible(A, Derived),
    __is_layout_compatible(A, Longer),
    __is_layout_compatible(Bits, MoreBits),
    __is_layout_compatible(Access, A),
    __is_layout_compatible(Nested, Nested2),
    __is_layout_compatible(U, V),
    __is_layout_compatible(U, W),

    __is_pointer_interconvertible_base_of(Base, Standard),
    __is_pointer_interconvertible_base_of(Standard, Base),
    __is_pointer_interconvertible_base_of(Second, Mixed),
    __is_pointer_interconvertible_base_of(Base, Virtual),
    __is_pointer_interconvertible_base_of(Second, NotStandard),
    __is_pointer_interconvertible_base_of(const Second, Second),
    __is_pointer_interconvertible_base_of(int, int),

    __builtin_is_implicit_lifetime(int),
    __builtin_is_implicit_lifetime(int&),
    __builtin_is_implicit_lifetime(void),
    __builtin_is_implicit_lifetime(UserDestructor[2]),
    __builtin_is_implicit_lifetime(Aggregate),
    __builtin_is_implicit_lifetime(UserDestructor),
    __builtin_is_implicit_lifetime(Constructed),
    __builtin_is_implicit_lifetime(NoTrivial),
    __builtin_is_implicit_lifetime(HoldsDestructor),
};
extern const int count = sizeof answers / sizeof *answers;
#else
extern "C" int printf(const char*, ...);
extern const int answers[];
extern const int count;

int main() {
  for (int i = 0; i < count; ++i) printf("%d", answers[i]);
  printf("\n");
}
#endif
