// Instruction operands that must be constants may be any constant
// expression, in a template too.
extern "C" int printf(const char*, ...);
typedef char Bytes __attribute__((vector_size(16)));
typedef int Ints __attribute__((vector_size(16)));
enum { EqualAny = 0x00, EqualOrdered = 0x0c, MostSignificant = 0x40 };
constexpr int lane(int i) { return i & 3; }
#define SSE42 __attribute__((target("sse4.2")))
int find(const Bytes* set, const Bytes* text);
int mixed(const Ints* v);
#ifdef CALLEE
SSE42 int find(const Bytes* set, const Bytes* text) {
  return __builtin_ia32_pcmpistri128(*set, *text, EqualAny | MostSignificant) * 10 + __builtin_ia32_pcmpistric128(*set, *text, EqualOrdered | 0);
}
#else
template <int N> SSE42 int pick(const Ints* v) { return __builtin_ia32_vec_ext_v4si(*v, lane(N + 1)); }
int mixed(const Ints* v) { return pick<0>(v) * 100 + pick<5>(v) * 10 + pick<-1>(v); }
int main() {
  Bytes vowels = {'a', 'e', 'i', 'o', 'u'}, text = {'s', 't', 'r', 'e', 'n', 'g', 't', 'h', ' ', 'a'}, word = {'r', 'h', 'y', 't', 'h', 'm'};
  Ints v = {1, 2, 3, 4};
  printf("find %d %d\n", find(&vowels, &text), find(&vowels, &word));
  printf("mixed %d\n", mixed(&v));
  return 0;
}
#endif
