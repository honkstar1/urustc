// Each new frame is stored a field at a time. Its next reader should
// be able to take each field from a single store.
struct Frame { int depth, left, right, phase; };

extern "C" __attribute__((noinline)) unsigned walk(Frame *first, int n)
{
    Frame *top = first;
    *top++ = {n, 0, 2, 0};
    unsigned result = 0;
    while (top != first) {
        Frame f = *--top;
        if (!f.depth) continue;
        if (!f.phase) {
            *top++ = {f.depth, f.left, f.right, 1};
            *top++ = {f.depth - 1, f.left, f.right, 0};
        } else {
            result += f.left * 3 + f.right;
            *top++ = {f.depth - 1, f.right, f.left, 0};
        }
    }
    return result;
}

int main()
{
    Frame stack[4];
    return walk(stack, 3) != 26;
}
