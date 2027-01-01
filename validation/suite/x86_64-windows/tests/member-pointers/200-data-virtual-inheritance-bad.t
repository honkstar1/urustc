// A data member pointer of a class with virtual inheritance is refused: "with virtual inheritance is not implemented".
// flags: --target=x86_64-pc-windows-msvc
struct V { int v; };
struct D : virtual V { int d; };
int D::*data = &D::d;
