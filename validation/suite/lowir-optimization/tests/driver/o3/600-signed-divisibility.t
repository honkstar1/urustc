// Eliminate the remainders in the two divisibility tests. The control
// in shared still needs the sign of a nonzero remainder.
extern "C" __attribute__((noinline)) bool even(int x)
{
    return x % 2 == 0;
}

extern "C" __attribute__((noinline)) bool unaligned(int x)
{
    return x % 8 != 0;
}

extern "C" __attribute__((noinline)) int shared(int x)
{
    int r = x % 8;
    return r == 0 ? 9 : r;
}

int main()
{
    return !even(-4) || even(-3) || unaligned(-16) || !unaligned(3)
        || shared(-11) != -3 || shared(-8) != 9;
}
