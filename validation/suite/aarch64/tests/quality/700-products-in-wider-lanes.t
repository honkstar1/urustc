// Sums of products. UMULL and SMULL multiply the lower halves of two registers into
// lanes of twice the width, UMULL2 and SMULL2 the upper halves, and no lane has to
// be extended first. Two registers in a row are one LDP.
extern "C" {
unsigned bytes(const unsigned char* p, const unsigned char* q, int n) {
  unsigned s = 5;
  for (int i = 0; i < n; ++i) s += (unsigned)p[i] * q[i];
  return s;
}
int signed_bytes(const signed char* p, const signed char* q, int n) {
  int s = 5;
  for (int i = 0; i < n; ++i) s += (int)p[i] * q[i];
  return s;
}
int mixed_bytes(const unsigned char* p, const signed char* q, int n) {
  int s = 5;
  for (int i = 0; i < n; ++i) s += (int)p[i] * q[i];
  return s;
}
unsigned words(const unsigned short* p, const unsigned short* q, int n) {
  unsigned s = 5;
  for (int i = 0; i < n; ++i) s += (unsigned)p[i] * q[i];
  return s;
}
long long long_words(const short* p, const short* q, int n) {
  long long s = 5;
  for (int i = 0; i < n; ++i) s += (long long)p[i] * q[i];
  return s;
}
unsigned long long ints(const unsigned* p, const unsigned* q, int n) {
  unsigned long long s = 5;
  for (int i = 0; i < n; ++i) s += (unsigned long long)p[i] * q[i];
  return s;
}
long long signed_ints(const int* p, const int* q, int n) {
  long long s = 5;
  for (int i = 0; i < n; ++i) s += (long long)p[i] * q[i];
  return s;
}
long long squares(const int* p, int n) {
  long long s = 5;
  for (int i = 0; i < n; ++i) s += (long long)p[i] * p[i];
  return s;
}
}
