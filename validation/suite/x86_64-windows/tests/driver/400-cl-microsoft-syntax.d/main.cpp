// A quoted name is looked for beside the file that has the directive, then
// beside the files that include it, the nearest first.
#include "outer/outer.h" ignored

static_assert(FOUND == 2);
static_assert(OWN == 1);

// Text after a directive is skipped.
#ifdef FOUND and more
int kept;
#else FOUND
#error "the group was not skipped"
#endif FOUND
#ifndef FOUND and more
#error "the group was not skipped"
#endif // FOUND
#undef OWN too

// A dependent member that has to be a type does not need its typename.
template <bool, class First, class Second>
struct Choice {
    typedef First type;
};
template <class First, class Second>
struct Choice<false, First, Second> {
    typedef Second type;
};
template <class Type>
using IsZero = typename Choice<Type::value == 0, int, char>::type;
template <class Type>
struct Traits {
    struct Count {
        enum { value = sizeof(Type) - 1 };
    };
};
template <class Type>
using NoCount = IsZero<Traits<Type>::Count>;

static_assert(sizeof(NoCount<char>) == sizeof(int));
static_assert(sizeof(NoCount<int>) == 1);

// A qualified value stays a value when a pack comes before the type parameter.
struct Shape {
    enum Kind { Round, Square, Flat };
};
template <int... Values, class Type, class Call>
constexpr int sum_over(Type base, Call call) {
    return (call(base + Values) + ...);
}
template <class Type>
constexpr int sum_kinds(Type base) {
    return sum_over<Shape::Round, Shape::Square, Shape::Flat>(
        base, [](int value) { return value; });
}
template <class Type>
constexpr int sum_dependent(Type base) {
    return sum_over<Type::Round, Type::Flat>(0, [](int value) { return value; });
}

static_assert(sum_kinds(10) == 33);
static_assert(sum_dependent(Shape()) == 2);
