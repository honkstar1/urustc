// A count of the bytes that pass a test needs lanes of eight bytes only for the sum.
extern "C" {
unsigned long lines(const unsigned char *text, unsigned long size) {
    unsigned long found = 0;
    for (unsigned long i = 0; i < size; ++i) found += text[i] == '\n';
    return found;
}
// 255 for each byte: sixteen of them do not fit in a byte, nor 65536 in 16 bits.
unsigned heavy(const unsigned char *text, unsigned long size) {
    unsigned sum = 7;
    for (unsigned long i = 0; i < size; ++i) if (text[i] > 200) sum += 255;
    return sum;
}
unsigned distance(const unsigned char *a, const unsigned char *b, unsigned long size) {
    unsigned sum = 0;
    for (unsigned long i = 0; i < size; ++i) {
        const int apart = a[i] - b[i];
        sum += apart < 0 ? -apart : apart;
    }
    return sum;
}
// The same bits stand for other numbers here.
unsigned signed_distance(const signed char *a, const signed char *b, unsigned long size) {
    unsigned sum = 0;
    for (unsigned long i = 0; i < size; ++i) {
        const int apart = a[i] - b[i];
        sum += apart < 0 ? -apart : apart;
    }
    return sum;
}
// Every count is stored.
unsigned long numbered(const unsigned char *text, unsigned long *line, unsigned long size) {
    unsigned long found = 1;
    for (unsigned long i = 0; i < size; ++i) {
        line[i] = found;
        found += text[i] == '\n';
    }
    return found;
}
}
