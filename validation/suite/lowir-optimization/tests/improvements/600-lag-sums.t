#include "../kernels/600-support.h"
extern "C" unsigned quality_kernel(QualityData* d, unsigned n) {
    for (unsigned r = 0; r < n; ++r) {
        for (unsigned lag = 1; lag <= 4; ++lag) {
            float sum = 0;
            for (unsigned j = 0; j < d->length; ++j) {
                float delta = float(d->x[j]) - float(d->x[j + lag]);
                sum += delta * delta;
            }
            d->z[lag - 1] = sum;
        }
        d->x[r & 15u] += 0.125;
    }
    return 0;
}
