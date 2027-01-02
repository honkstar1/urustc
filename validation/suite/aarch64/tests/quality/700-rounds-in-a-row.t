// A round of a wide loop that handles two registers of an array finds the second
// one at the address of the first plus a constant. Then one LDP or STP moves both,
// and nothing computes a second index.
extern "C" {
long long sum(const int* p, long n) {
  long long s = 5;
  for (long i = 0; i < n; ++i) s += p[i];
  return s;
}
void add(int* __restrict to, const int* p, const int* q, long n) {
  for (long i = 0; i < n; ++i) to[i] = p[i] + q[i];
}
double largest(const double* p, long n) {
  double most = 0;
  for (long i = 0; i < n; ++i) most = p[i] > most ? p[i] : most;
  return most;
}
}
