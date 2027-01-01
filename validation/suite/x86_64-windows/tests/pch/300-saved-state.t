// Preprocessor and pragma state at the end of a saved header: a pushed macro,
// __COUNTER__, open pack levels, a data segment, a linker comment, include
// once; and specializations, lambdas, virtual bases, thread locals and dynamic
// initializers that the unit goes on from.
#ifdef CALLEE
int from_callee = 0;
#else
struct Inner { char c; int i; };
#pragma pack(pop)
struct One { char c; int i; };
#pragma pack(pop)
struct Natural { char c; int i; };
int placed = 3;
#pragma data_seg(pop, kept)
struct Diamond : Left, Right { int id() const override { return 12; } };
int main() {
  printf("%d\n", MODE);
#pragma pop_macro("MODE")
  printf("%d\n", MODE);
  printf("%d %d %d\n", first_count, second_count, __COUNTER__);
  printf("%d %d %d %d\n", int(sizeof(Packed)), int(sizeof(Inner)), int(sizeof(One)), int(sizeof(Natural)));
  printf("%d %d %d\n", Pair<int>::which(), Pair<int*>::which(), Pair<int, char>::which());
  int once = cached('a'), again = cached('b'), other = cached(2L);
  printf("%d %d %d\n", once, again, other);
  printf("%d %d %g\n", stored(5), closure(21), closure(1.25));
  Diamond diamond;
  Base* base = &diamond;
  printf("%d %d %d\n", base->id(), diamond.l + diamond.r, int(sizeof(Diamond)));
  Lazy lazy;
  printf("%d %d %d\n", (lazy.*lazy.pick())(21), alias::version, version);
  printf("%d %d %d %d\n", shared_value, per_thread, from_header.value, placed);
}
#endif
