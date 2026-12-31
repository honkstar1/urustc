using Word = unsigned long long;
struct Header { Word kind:8, flags:8, count:16, reserved:30, check:2; };

extern "C" __attribute__((noinline)) unsigned decode(Word word)
{
    Header h;
    __builtin_memcpy(&h, &word, 8);
    h.flags ^= h.kind;
    h.check = h.count & 3;
    return h.count + h.flags * 16u + h.check;
}

extern "C" __attribute__((noinline)) Word replace(Word old, unsigned a, unsigned b, unsigned c)
{
    old = (old & ~0xffffffffULL) | a;
    old = (old & ~(0xffffULL << 32)) | (Word(b & 65535) << 32);
    return (old & 0xffffffffffffULL) | (Word(c) << 48);
}

extern "C" __attribute__((noinline)) unsigned overlap(Word old, unsigned x)
{
    Word changed = (old & ~0xff00ULL) | (Word(x & 255) << 8);
    return (changed >> 12) & 255;
}

int main()
{
    return decode(0x12355678ULL) != 0x1516
        || replace(~0ULL, 3, 7, 11) != 0x000b000700000003ULL
        || overlap(0xabcd0000ULL, 0x45) != 0xd4;
}
