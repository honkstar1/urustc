#include "../kernels/600-support.h"
extern "C" int abs(int);
extern "C" __attribute__((noinline))
unsigned row_distance(const unsigned char* a, const unsigned char* b) {
    unsigned sum = 0;
    for (unsigned j = 0; j < 16; ++j)
        sum += abs(int(a[j]) - int(b[j]));
    return sum;
}

extern "C" unsigned quality_kernel(QualityData* d, unsigned n) {
    const unsigned char* a = d->bytes;
    const unsigned char* b = a + (d->alias ? d->alias - 1 : 16);
    unsigned sum = 0;
    for (unsigned r = 0; r < n; ++r) {
        sum += row_distance(a, b);
        d->bytes[r & 15u] ^= static_cast<unsigned char>(r + 1);
    }
    return sum;
}
