// A constant condition rules out the operand that makes a temporary, whose
// cleanup runs only if it was made.
extern "C" int printf(const char *, ...);
struct Text { int id; Text(int i); Text(const Text &o); ~Text(); };
int show(const Text &a, const Text &b);
#ifdef CALLEE
Text::Text(int i) : id(i) { printf("+%d\n", id); }
Text::Text(const Text &o) : id(o.id + 10) { printf("+%d\n", id); }
Text::~Text() { printf("~%d\n", id); }
int show(const Text &a, const Text &b) { printf("%d %d\n", a.id, b.id); if (b.id == 99) throw 5; return a.id; }
#else
Text made(int i) { return Text(i); }
int main() {
  Text kept(1);
  try {
    show(true ? kept : made(2), kept);
    show(kept, false ? made(3) : Text(4));
    show(!true ? (const Text &)made(5) : kept, kept);
    show(kept, true ? made(6) : kept);
    if (!true && show(made(7), kept)) printf("no\n");
    while (!true && show(made(8), kept)) printf("no\n");
    Text chosen = false ? made(9) : made(20);
    show(chosen, !false ? made(99) : made(98));
  } catch (int e) { printf("caught %d\n", e); }
}
#endif
