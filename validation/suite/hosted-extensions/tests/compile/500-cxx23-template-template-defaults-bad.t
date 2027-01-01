// The left-out arguments differ between the parameters, so neither template is more specialized: "ambiguous call to overloaded function".
template<class T> struct A {};
template<class T, class U = A<T>> struct V {};
template<template<class> class B, class O, class P> void f(B<O> const&, B<P> const&);
template<template<class, class> class B, class O, class L, class P, class M> void f(B<O, L> const&, B<P, M> const&);
void g(V<int> a, V<char> b) { f(a, b); }
