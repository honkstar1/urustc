// Unsigned words divided by literals whose factor needs 33 bits (7, 50000 and
// 1000003), which UMULL cannot take. Shifted up to 64 bits, the factor's product
// has the quotient in its upper half: UMULH and no shift. A word's register can
// have other bits in its upper half, as in lower_half, which are not divided.
// For 16 bits a factor of 17 bits is enough.
extern "C" __attribute__((noinline)) unsigned sevenths(const unsigned* x, int n) {
    unsigned s = 0;
    for (int i = 0; i < n; ++i)
        s += x[i] / 7;
    return s;
}

extern "C" __attribute__((noinline)) unsigned rests(const unsigned* x, int n) {
    unsigned s = 0;
    for (int i = 0; i < n; ++i)
        s = s * 3 + x[i] % 50000;
    return s;
}

extern "C" __attribute__((noinline)) unsigned both(unsigned x) {
    return x / 1000003 + x % 1000003;
}

extern "C" __attribute__((noinline)) unsigned lower_half(unsigned long x) {
    return (unsigned)x / 7;
}

extern "C" __attribute__((noinline)) unsigned half_word(unsigned short x) {
    return x / 7u;
}
