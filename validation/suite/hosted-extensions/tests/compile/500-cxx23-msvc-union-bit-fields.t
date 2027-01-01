// A bit-field fills its unit when the msvc target asks whether a union has
// unique object representations.
#define UNIQUE(...) __has_unique_object_representations(__VA_ARGS__)
enum class Kind : unsigned char { leaf };
struct Leaf { Kind kind : 5; unsigned char unused : 3; };
union Innermost { Kind kind : 5; Leaf leaf; };
struct Loose { unsigned char flag : 1, ranges : 7; Innermost innermost; unsigned short version; };
static_assert(UNIQUE(Leaf) && UNIQUE(Innermost) && UNIQUE(Loose));
// Members smaller than the union and padding still count.
union Uneven { unsigned char low : 5; unsigned short all; };
struct Padded { unsigned char low : 5; };
static_assert(!UNIQUE(Uneven) && !UNIQUE(Padded));
