// `static` on a member template defined outside its class is not C++.
struct S { template <int V> static int get(); };
template <int V> static int S::get() { return V; }
int main() { return S::get<0>(); }
