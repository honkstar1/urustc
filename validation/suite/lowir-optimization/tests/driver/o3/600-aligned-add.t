// Combine consecutive advances to aligned values. A different low bit
// pattern, even on just one path, still needs the second mask.
extern "C" __attribute__((noinline)) unsigned twice(unsigned x)
{
    unsigned next = (x | 7) + 1;
    return (next | 7) + 1;
}

extern "C" __attribute__((noinline)) unsigned mixed(unsigned x, bool choose)
{
    unsigned next = choose ? (x | 7) + 1 : x;
    return (next | 7) + 1;
}

int main()
{
    return twice(3) != 16 || twice(~0u) != 8
        || mixed(3, true) != 16 || mixed(3, false) != 8;
}
