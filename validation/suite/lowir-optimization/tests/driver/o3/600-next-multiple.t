// Skip the search for the next multiple. Preserve the last pre-increment
// value and all effects of the loop in the control.
extern "C" __attribute__((noinline)) unsigned next(unsigned i)
{
    do { ++i; } while (i & 7);
    return i;
}

extern "C" __attribute__((noinline)) int previous(int i)
{
    int before;
    do { before = i++; } while (i % 2 != 0);
    return before;
}

extern "C" __attribute__((noinline)) unsigned observed(unsigned i, volatile unsigned *p)
{
    do { *p = *p + 1; ++i; } while (i & 7);
    return i;
}

int main()
{
    unsigned hits = 0;
    return next(8) != 16 || next(11) != 16 || next(~0u - 2) != 0
        || previous(-4) != -3 || previous(5) != 5
        || observed(3, &hits) != 8 || hits != 5;
}
