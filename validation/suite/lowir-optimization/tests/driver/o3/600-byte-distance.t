// A complete row, a partial row with an initial sum, and signed input.
extern "C" int abs(int);

extern "C" __attribute__((noinline))
unsigned row(const unsigned char* a, const unsigned char* b)
{
    unsigned total = 0;
    for (unsigned i = 0; i < 16; ++i)
        total += abs(int(a[i]) - int(b[i]));
    return total;
}

extern "C" __attribute__((noinline))
unsigned distance(const unsigned char* a, const unsigned char* b, unsigned n, unsigned total)
{
    for (unsigned i = 0; i < n; ++i)
        total += abs(int(a[i]) - int(b[i]));
    return total;
}

extern "C" __attribute__((noinline))
unsigned signed_row(const signed char* a, const signed char* b, unsigned n)
{
    unsigned total = 0;
    for (unsigned i = 0; i < n; ++i)
        total += abs(int(a[i]) - int(b[i]));
    return total;
}

int main()
{
    const unsigned char a[17] = {255, 0, 0, 0, 0, 0, 0, 0, 1};
    const unsigned char b[17] = {0, 255, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 3};
    const signed char c[16] = {-1}, d[16] = {1};
    return row(a, b) != 517 || signed_row(c, d, 16) != 2
        || distance(a, b, 17, ~0u) != 519 || distance(a, b, 15, 2) != 519
        || distance(nullptr, nullptr, 0, 9) != 9;
}
