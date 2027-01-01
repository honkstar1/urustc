// The msvc target spells the attribute [[msvc::no_unique_address]].
#if __has_cpp_attribute(msvc::no_unique_address) != 201803
#error missing attribute
#endif
struct E {};
struct S { [[msvc::no_unique_address]] E e; int i; };
static_assert(sizeof(S) == 4);
template <class T> struct D { mutable int c = 0; [[msvc::no_unique_address]] mutable T t; };
static_assert(sizeof(D<E>) == 4 && sizeof(D<char>) == 8);
