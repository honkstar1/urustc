// restrict qualifies pointers and references only; expected: "restrict requires a pointer or reference"
template<class T> struct A { T __restrict m; };
A<int> a;
