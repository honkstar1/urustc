// A converted constant expression has no floating conversions: rejected, as by clang.

template<double D> struct S {};

S<1.5f> promoted;
