// A literal goes with the code that used it, and a used one stays, whatever
// names it: code, a table, the address of another constant or a handler.
extern "C" int printf(const char *, ...);

static const char *unneeded_function() { return "unneeded_literal"; }
static const char *const unneeded_names[] = {"unneeded_first", "unneeded_second"};
template <class T> static const char *unneeded_template(T) { return "unneeded_template_literal"; }

#ifdef CALLEE
namespace {
struct Local { int value; };
struct Pair { const char *name; const char *const *more; };
constexpr const char *tail[] = {"third", "fourth"};
constexpr Pair pairs[] = {{"first", tail}, {"second", tail + 1}};
}
const char *name(int i) { return pairs[i & 1].name; }
const char *more(int i) { return *pairs[i & 1].more; }
int caught(int i) {
    try {
        if (i > 1)
            throw Local{i};
        if (i == 1)
            throw "text";
    } catch (const Local &local) {
        return local.value;
    } catch (const char *text) {
        return text[1];
    }
    return 0;
}
// A switch on dense values may go through a table.
const char *spelled(int i) {
    switch (i) {
    case 0: return "zero";
    case 1: return "one";
    case 2: return "two";
    case 3: return "three";
    case 4: return "four";
    case 5: return "five";
    default: return "many";
    }
}
#else
const char *name(int i);
const char *more(int i);
int caught(int i);
const char *spelled(int i);

int main() {
    for (int i = 0; i < 7; ++i)
        printf("%s %s %d %s\n", name(i), more(i), caught(i), spelled(i));
}
#endif
