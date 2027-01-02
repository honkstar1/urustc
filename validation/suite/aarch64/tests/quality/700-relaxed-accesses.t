// A relaxed atomic access is a plain load or store of an aligned address, so it
// can name a field, an element or a place in a page like any other.
extern "C" {
typedef unsigned long word;
struct Queue {
    word head, tail;
    unsigned size;
    word slots[16];
};
word pending;

void advance(Queue* q, word tail) {
    __atomic_store_n(&q->tail, tail, __ATOMIC_RELAXED);
    __atomic_store_n(&q->size, 7u, __ATOMIC_RELAXED);
}
word slot(const Queue* q, word at) {
    return __atomic_load_n(&q->slots[at & 15], __ATOMIC_RELAXED);
}
bool idle() {
    return __atomic_load_n(&pending, __ATOMIC_RELAXED) == 0;
}
// Two fields are still a pair.
word length(const Queue* q) {
    return __atomic_load_n(&q->tail, __ATOMIC_RELAXED) - __atomic_load_n(&q->head, __ATOMIC_RELAXED);
}
// Both may be the same queue. The second load of its tail must not see an older
// value than the first one, so it cannot move up to the load of the head.
word watched(const Queue* p, const Queue* q) {
    const word head = __atomic_load_n(&p->head, __ATOMIC_RELAXED);
    const word first = __atomic_load_n(&q->tail, __ATOMIC_RELAXED);
    const word second = __atomic_load_n(&p->tail, __ATOMIC_RELAXED);
    return head * 100 + first * 10 + second;
}
}
