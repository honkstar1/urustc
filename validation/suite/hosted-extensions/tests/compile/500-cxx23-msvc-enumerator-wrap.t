// Microsoft's enumerations without a base are ints, and their values wrap.
enum Flags { high = 0x80000000, next, all = 0xffffffff, none };
static_assert(high < 0 && next == -2147483647 && all == -1 && none == 0);
enum Wide { wide = 0x1ffffffffLL };
static_assert(wide == -1 && sizeof(Wide) == 4);
enum Last { last = 0x7fffffff, after };
static_assert(after == -2147483647 - 1);
enum Opaque;
enum Opaque { top = 0x80000000 };
static_assert(top < 0);
template <class T> struct Holder {
    enum { value = sizeof(T) * 0x80000000u, following };
};
static_assert(sizeof(decltype(Holder<char>::value)) == 4);
