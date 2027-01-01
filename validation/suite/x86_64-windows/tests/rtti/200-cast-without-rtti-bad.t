// dynamic_cast with -fno-rtti is refused: "require RTTI".
// flags: --target=x86_64-pc-windows-msvc -fno-rtti
struct P { virtual void g() {} };
struct Q : P {};
Q *h(P *p) { return dynamic_cast<Q *>(p); }
