// The optimizer takes away the slots of locals that live in registers and
// numbers the rest anew. The tables must still find the frame's own.
extern "C" int printf(const char *, ...);
struct Note { const char *name; int value; Note(const char *n, int v) : name(n), value(v) {} ~Note() { printf("~%s %d\n", name, value); } };
struct Error { int code; int more[5]; Error(int c) : code(c), more{c, c, c, c, c} {} Error(const Error &e) : code(e.code), more{e.more[0], 2, 3, 4, 5} {} ~Error() { printf("~Error %d\n", code); } };
void fail(int code);
int run(int n);
int reset(int *pool);
#ifdef CALLEE
// Inlined three deep, with a region whose slots all go away.
struct Where { const char *file; int line; };
static __forceinline void forget(const void *) {}
struct Scope { inline Scope(int, bool = false, Where = {"here", 7}) {} inline ~Scope() { forget(this); } };
struct Base {
  int *pool = nullptr;
  void sync(bool) { if (pool) { static struct Id {} id; Scope scope(*pool); } }
  void ensure(bool = true, bool late = false) { bool sure = true; if (sure) sync(late); }
  virtual ~Base() {}
};
struct Owner { void reset(); Base *task; };
void Owner::reset() { if (task) task->ensure(); }
int reset(int *pool) { Base task; task.pool = pool; Owner{&task}.reset(); Owner{nullptr}.reset(); return pool ? *pool : 0; }
void fail(int code) { if (code) throw Error(code); printf("no failure\n"); }
struct Map { int *data; int size; int count; };
static inline int mix(int a, int b) { int x = a * 3, y = b * 5, z = x ^ y; Map m = {&z, x, y}; for (int i = 0; i < m.size % 4; ++i) { int t = z + i; z = t * 7 + *m.data; } return z + m.count; }
static inline int spread(int n) { int a = mix(n, 1), b = mix(a, 2), c = mix(b, 3), d = mix(c, 4); int all[4] = {a, b, c, d}; int s = 0; for (int v : all) s += v & 15; return s; }
// Proven not to throw, which takes its region away.
__declspec(noinline) static int quiet(int a) { return a * 7 + 1; }
int run(int n) {
  int before = spread(n), kept = before & 7;
  int a = n + 1, b = a * 2, c = b - n, d = c ^ a, e = d + b, f = e * c, g = f - d, h = g ^ e;
  int i = h + a, j = i * b, k = j - c, l = k ^ d, m = l + e, o = m * f, p = o - g, q = p ^ h;
  kept += (a + b + c + d + e + f + g + h + i + j + k + l + m + o + p + q) & 15;
  Note outer("outer", kept);
  int copies[3] = {before, before + 1, before + 2};
  int total = 0;
  for (int c : copies) total += c & 3;
  { Note calm("calm", 0); total += quiet(total) & 3; }
  try {
    int inside = spread(total);
    Note inner("inner", inside & 7);
    fail(n);
    total += inside & 1;
  } catch (const Error &e) {
    total += e.code + e.more[0];
    try { Note again("again", e.code); fail(n + 1); } catch (Error f) { total += f.code * 10 + f.more[4]; }
  } catch (int) { total = -1; }
  return total + kept;
}
#else
int main() { int pool = 3; printf("reset %d %d\n", reset(&pool), reset(nullptr)); for (int n = 0; n < 3; ++n) printf("run %d\n", run(n)); return 0; }
#endif
