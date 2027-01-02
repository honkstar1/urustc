// Values stay in rdi and rsi over calls of Windows' convention, and a function
// gives both back to its caller. A copy and an assembly block change them.
extern "C" int printf(const char *, ...);

#define KEPT __declspec(noinline)
typedef long long word;

struct Large { word at[40]; };

word leaf(word a, word b);
word busy(word a, word b, word c, word d);
word other(word a, word b, word c);
word mixed(word a, word b, word c, word (*hook)(word, word));
word copies(Large *to, const Large *from, word a, word b);
word assembly(word a, word b, word c);
word caught(word a, word b, word c);
word loops(const word *v, int n, word (*hook)(word, word));
word outward(word a, word b, word c, word (*hook)(word, word));

#ifdef CALLEE
KEPT word leaf(word a, word b) { return a * 3 + b; }
KEPT word busy(word a, word b, word c, word d) {
  word e = a * b, f = b * c, g = c * d, h = d * a, i = a + c, j = b + d;
  for (int k = 0; k < 5; k++) {
    a += e ^ f; b += f ^ g; c += g ^ h; d += h ^ i; e += i ^ j; f += j ^ a;
    g += a ^ c; h += b ^ d; i += c ^ e; j += d ^ f;
  }
  return a ^ b ^ c ^ d ^ e ^ f ^ g ^ h ^ i ^ j;
}
KEPT word other(word a, word b, word c) {
  word r = a * 100 + b * 10 + c;
  asm volatile("movq $-1, %%rdi; movq $-2, %%rsi" ::: "rdi", "rsi");
  return r;
}
KEPT word mixed(word a, word b, word c, word (*hook)(word, word)) {
  word x = hook(a, b), y = hook(b, c);
  word z = other(x, y, a);
  word w = hook(z, c);
  return x + y * 2 + z * 3 + w * 5 + a * 7 + b * 11 + c * 13;
}
KEPT word copies(Large *to, const Large *from, word a, word b) {
  word x = leaf(a, b);
  *to = *from;
  word y = leaf(b, x);
  Large zero = {};
  zero.at[7] = y;
  to[1] = zero;
  return x + y * 2 + a * 3 + b * 5 + to->at[39] + to[1].at[7];
}
KEPT word assembly(word a, word b, word c) {
  word x = leaf(a, b), y;
  asm volatile("movq $5, %%rdi; movq $6, %%rsi; leaq (%%rdi,%%rsi), %0" : "=r"(y)
               :: "rdi", "rsi");
  return x + y * 2 + leaf(b, c) * 3 + a * 5 + b * 7 + c * 11;
}
KEPT word thrower(word a) {
  if (a & 1) throw a;
  return busy(a, 1, 2, 3);
}
KEPT word caught(word a, word b, word c) {
  word sum = 0;
  for (word i = a; i < a + 4; i++) {
    try {
      sum += thrower(i) + b;
    } catch (word w) {
      sum += leaf(w, c) * b + i;
    }
  }
  return sum + a + b * 2 + c * 3;
}
KEPT word loops(const word *v, int n, word (*hook)(word, word)) {
  word sum = 0, last = 1;
  for (int i = 0; i < n; i++)
    for (int j = i; j < n; j++) {
      last = hook(v[j] + last, sum);
      sum += last % 1009;
    }
  return sum + last;
}
KEPT word outward(word a, word b, word c, word (*hook)(word, word)) {
  word x = hook(a, b), y = hook(b, c);
  return x + y * 2 + a * 3 + b * 5 + c * 7;
}
#else
KEPT word inward(word a, word b) { return busy(a, b, a, b) % 1000 + a; }
int main() {
  Large from, to[2];
  for (int i = 0; i < 40; i++) from.at[i] = i * i;
  for (int pass = 0; pass < 2; pass++) {
    word (*hook)(word, word) = pass ? inward : leaf;
    printf("%lld %lld\n", mixed(1, 2, 3, hook), outward(4, 5, 6, hook));
    printf("%lld %lld\n", loops(from.at, 9, hook), copies(to, &from, 3 + pass, 4));
    printf("%lld %lld\n", assembly(7, 8, 9 + pass), caught(10 + pass, 11, 12));
  }
}
#endif
