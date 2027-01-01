template<class T, bool Null> struct Ptr { Ptr(T*) {} Ptr(const Ptr&) = default; };
template<class T> using Ref = Ptr<T, false>;
void f(Ptr<int, true> nullable) { Ref ref = nullable; }
