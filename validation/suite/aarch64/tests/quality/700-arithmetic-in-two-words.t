// Numbers of 128 bits that stay in pairs of registers. `hash` reads both halves
// of a product by a constant in each round, `scale` carries the high half of a
// product over to the next word, and the sums, differences and comparisons
// pass a carry from the low words to the high ones.
extern "C" {
typedef unsigned long word;
typedef unsigned __int128 pair;
typedef __int128 number;

word hash(const word *p, word n, word h) {
    for (word i = 0; i != n; i++) {
        pair product = (pair)(h ^ p[i]) * 0x9e3779b97f4a7c15ul;
        h = (word)product ^ (word)(product >> 64);
    }
    return h;
}
word scale(word *p, word n, word factor) {
    word carry = 0;
    for (word i = 0; i != n; i++) {
        pair product = (pair)p[i] * factor + carry;
        p[i] = (word)product;
        carry = (word)(product >> 64);
    }
    return carry;
}
pair sum(pair a, pair b) { return a + b; }
pair difference(pair a, pair b) { return a - b; }
number negative(number a) { return -a; }
pair product(pair a, pair b) { return a * b; }
long signed_high(long a, long b) { return (long)((number)a * b >> 64); }
int less(pair a, pair b) { return a < b; }
number larger(number a, number b) { return a > b ? a : b; }
word count_if(pair a, pair b, word n) { return a <= b ? n + 1 : n; }
}
