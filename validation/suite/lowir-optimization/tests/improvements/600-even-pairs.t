#include "../kernels/600-support.h"
extern "C" unsigned quality_kernel(QualityData* d, unsigned n) {
    unsigned x = d->values[d->alias], first = 0, sum = 0;
    bool pending = false;
    while (n) {
        if (++x & 1u) continue;
        if (pending) {
            sum += first + x;
            --n;
        } else {
            first = x;
        }
        pending = !pending;
    }
    return sum;
}
