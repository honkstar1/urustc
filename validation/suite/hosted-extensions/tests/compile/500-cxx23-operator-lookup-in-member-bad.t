// A member operator of another class is no candidate: expected "invalid operands".
struct T { int v; };
struct C {
    T one{1}, two{2};
    bool operator<(const T&) const { return false; }
    bool less() { return one < two; }
};
int main() { return 0; }
