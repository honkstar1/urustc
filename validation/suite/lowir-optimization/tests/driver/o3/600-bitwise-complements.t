// Fold operations on a value and its complement. Keep distinct operands.
extern "C" __attribute__((noinline)) unsigned zero(unsigned x, unsigned y)
{
    unsigned bits = x & y;
    return bits & ~bits;
}

extern "C" __attribute__((noinline)) unsigned ones(unsigned x) { return ~x | x; }
extern "C" __attribute__((noinline)) unsigned flip(unsigned x) { return x ^ ~x; }
extern "C" __attribute__((noinline)) unsigned keep(unsigned x, unsigned y)
{
    return x & ~y;
}

int main()
{
    return zero(7, 11) || ones(3) != ~0u || flip(7) != ~0u || keep(7, 11) != 4;
}
