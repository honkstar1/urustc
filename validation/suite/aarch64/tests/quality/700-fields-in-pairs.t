// One instruction loads two neighbours of memory. Which field goes with which
// depends on all that are read, and the second load of a pair may come long
// after the first in the source.
extern "C" {
struct Ray {
    float ox, oy, oz, dx, dy, dz;
};

// Six fields are three pairs, whichever of them is read first.
float mixed(const Ray* r) {
    return (r->oz - r->ox) * (r->oy - r->dx) * (r->dz - r->dy);
}
long words(const long* p) {
    return (p[2] - p[0]) * (p[1] - p[3]) * (p[5] - p[4]);
}
// Work stands between the two halves of the second pair.
float late(const Ray* r) {
    const float a = r->ox * r->oy;
    const float b = r->dx + a;
    return b * b - a * r->dy;
}
// What was written may be what is read next.
float written(const Ray* r, float* to) {
    const float a = r->ox;
    *to = a + 1;
    return a * r->oy;
}
// Four stores are two pairs, too: if the first two went together, the others
// would be left alone.
void stored(long* p, long a, long b, long c, long d) {
    p[1] = a;
    p[2] = b;
    p[0] = c;
    p[3] = d;
}
// Between two fields there may be one that is not read.
float apart(const Ray* r) {
    return r->ox - r->oz * r->dy;
}
}
