// Frames of a page and more are probed before the stack pointer passes them.
#ifdef CALLEE
static int sum(volatile char *p, int n) { int s = 0; for (int i = 0; i < n; i += 512) { p[i] = (char)(i / 512); s += p[i]; } return s; }
int page(void) { volatile char a[4096]; return sum(a, sizeof a); }
int near_page(int k) { volatile char a[4080]; return sum(a, sizeof a) + k; }
int pages(void) { volatile char a[70000]; return sum(a, sizeof a); }
int huge(int a, int b, int c, int d, int e, int f) { volatile char x[700000]; return sum(x, sizeof x) + a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6; }
double fl(double x, float y) { volatile char a[9000]; volatile double d = x; int s = sum(a, sizeof a); return d * y + s; }
#else
int printf(const char *, ...);
int page(void); int near_page(int); int pages(void); int huge(int, int, int, int, int, int); double fl(double, float);
static int deep(int n) { return n ? deep(n - 1) + huge(1, 2, 3, 4, 5, 6) % 7 : pages(); }
int main(void) { printf("%d %d %d %d %g %d\n", page(), near_page(7), pages(), huge(1, 2, 3, 4, 5, 6), fl(1.5, 3), deep(3)); return 0; }
#endif
