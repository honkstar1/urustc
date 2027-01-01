// The initializer of an explicit specialization is access-checked.
class Outer { struct P { static constexpr int v = 7; }; };
template <class T> int vt = 0;
template <> int vt<int> = Outer::P::v;
int main() { return 0; }
