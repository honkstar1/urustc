// A constexpr local has the same value in every call, as a fresh object.
struct Table
{
    unsigned long long low = 0;
    unsigned long long high = 0;
    constexpr Table(const char* text)
    {
        for (; *text; ++text) {
            set(static_cast<unsigned char>(*text));
        }
    }
    constexpr void set(unsigned at)
    {
        (at < 64 ? low : high) |= 1ull << (at & 63);
    }
    constexpr bool has(char c) const
    {
        unsigned at = static_cast<unsigned char>(c);
        return ((at < 64 ? low : high) >> (at & 63)) & 1;
    }
};

constexpr bool name_char(char c)
{
    constexpr Table names("abcdefghijklmnopqrstuvwxyz0123456789_");
    return names.has(c);
}

constexpr int count_names(const char* text)
{
    int count = 0;
    for (; *text; ++text) {
        count += name_char(*text);
    }
    return count;
}
static_assert(count_names("a_1 B-2 zz") == 6);

// The calls do not share the object.
struct Counter
{
    mutable int value = 5;
    constexpr int next() const { return ++value; }
};
constexpr int twice(int rounds)
{
    constexpr Counter counter{};
    int first = counter.next();
    return rounds ? first * 100 + twice(rounds - 1) : first * 10 + counter.next();
}
static_assert(twice(2) == 600 + 600 + 67);

constexpr bool distinct(const Counter* outer)
{
    constexpr Counter counter{};
    return outer ? outer != &counter && counter.value == 5
                 : (counter.next(), distinct(&counter));
}
static_assert(distinct(nullptr));

// Values that hold addresses, a union, a base and array elements.
constexpr int shared[] = {3, 4, 5};
struct Base { int base = 7; };
union Either { int number; const int* place; constexpr Either(const int* p) : place(p) {} };
struct Whole : Base
{
    Either either;
    const char* text;
    int rows[2][3];
    int Base::*member;
};
constexpr int whole(int at)
{
    constexpr Whole w{{}, &shared[1], "xyz", {{1, 2}, {4}}, &Base::base};
    constexpr const int& reference = shared[2];
    constexpr int numbers[] = {count_names("a:b") + 39, 9};
    return *w.either.place + w.text[at] + w.rows[1][0] + w.rows[0][2]
        + w.*w.member + reference + numbers[0];
}
static_assert(whole(0) + whole(2) == 2 * (4 + 4 + 7 + 5 + 41) + 'x' + 'z');

// Each specialization has its own.
template<int N> constexpr int scaled(int by)
{
    constexpr struct { int values[3]; } local{{N, N + 1, N + 2}};
    return local.values[by] * by;
}
static_assert(scaled<3>(1) + scaled<10>(2) + scaled<3>(2) == 4 + 24 + 10);

int main()
{
    return count_names("ok") == 2 && twice(1) == 667 ? 0 : 1;
}
