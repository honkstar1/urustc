// A trap is written as a call in LowIR, but the machine has an instruction for
// it. A function that calls nothing else needs no frame, not even on the way to
// the trap, and no library has a function of that name.
extern "C" {
long spend(long* left, long cost) {
    long rest = *left - cost;
    if (rest < 0) __builtin_trap();
    *left = rest;
    return rest * cost;
}
// What was written before the trap stays written.
long note(long* log, long n) {
    *log = n;
    if (n > 5) __builtin_trap();
    return n + 1;
}
}
