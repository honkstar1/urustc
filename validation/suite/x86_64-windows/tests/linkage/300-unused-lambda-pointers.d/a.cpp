// What the optimizer leaves without a use: an inline function, and the
// function that its lambda converts to. Microsoft's linkers want a definition
// of whatever either one refers to.
void defined_nowhere(int);
using Callback = int (*)(int);

int calls;
__declspec(noinline) inline int apply(Callback f, int value) { return ++calls + f(value); }

__declspec(noinline) inline int unused(int value) {
  return apply([](int a) { defined_nowhere(a); return a; }, value);
}
inline bool never() { return false; }

static Callback table[] = {[](int a) { return a + 11; }, [](int a) { return a * 13; }};
int used(int value) {
  if (never())
    return unused(value);
  return apply([](int a) { return a - 3; }, table[value & 1](value));
}
