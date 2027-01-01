// What a constant condition rules out is left out at every level: the object
// does not name the functions there, which nothing defines.
extern "C" int printf(const char *, ...);
#ifdef CALLEE
int next(int v) { return v + 1; }
#else
int next(int v);
bool undefined(); void also_undefined(); int &undefined_place();
#define SHIPPING 0
#define EDITOR 1
struct Guard { int id; ~Guard() { printf("~%d\n", id); } operator bool() const { return id; } };
Guard undefined_guard();
Guard made(int id) { return SHIPPING ? undefined_guard() : Guard{id}; }
int main() {
  if (!EDITOR && undefined()) also_undefined();
  if (!(EDITOR || undefined())) also_undefined(); else printf("else\n");
  if (next(1) == 3) printf("no\n");
  else if (SHIPPING && undefined()) also_undefined();
  while (!EDITOR && undefined()) also_undefined();
  for (; !EDITOR && undefined();) also_undefined();
  do printf("once\n"); while (!EDITOR && undefined());
  int count = 0;
  while (EDITOR && count < 3) ++count;
  int value = SHIPPING && !EDITOR ? undefined() : next(3);
  bool both = !SHIPPING && !(!EDITOR || SHIPPING), neither = !EDITOR && undefined();
  bool right = !SHIPPING && Guard{5};
  if (!SHIPPING && (Guard{6} || next(0))) printf("guard\n");
  (SHIPPING ? undefined_place() : value) += 2;
  EDITOR ? (void)printf("kept\n") : also_undefined();
  Guard object = EDITOR ? made(7) : undefined_guard();
  int nested = SHIPPING ? undefined() : EDITOR ? next(8) : undefined();
  printf("%d %d %d %d %d %d\n", value, both, neither, right, count, nested);
}
#endif
