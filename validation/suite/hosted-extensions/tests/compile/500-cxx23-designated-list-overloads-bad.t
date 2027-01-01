// Both aggregates have the designated member, so the call stays ambiguous: expected "ambiguous".
struct Params { int channels = 0; };
struct Other { int channels = 0; };
int pick(const Params& p) { return p.channels; }
int pick(const Other& o) { return o.channels; }
int main() { return pick({.channels = 4}); }
