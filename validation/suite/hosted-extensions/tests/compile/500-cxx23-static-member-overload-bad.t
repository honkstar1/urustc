// A static and a ref-qualified member with the same parameters: "a static and a non-static member function with the same parameters".
struct S {
    void f(int) const &;
    static void f(int);
};
