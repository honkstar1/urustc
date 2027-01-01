// Only the declaration is exempt: the body of an explicit specialization
// is access-checked.
class Outer { struct P {}; };
template <class T> int fn() { return 0; }
template <> int fn<int>() { Outer::P p; return 0; }
int main() { return 0; }
