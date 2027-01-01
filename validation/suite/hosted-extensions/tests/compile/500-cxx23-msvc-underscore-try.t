// The single-underscore spellings _try, _finally and _leave.
int f(int n) { _try { n = 1; } _finally { n++; } return n; }
int g(int n) { __try { if (n) _leave; n = 2; } __finally { n++; } return n; }
