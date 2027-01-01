// A property without a put accessor cannot be written: "the property has no put accessor".
struct S {
    int get();
    __declspec(property(get=get)) int p;
};
void f(S& s) { s.p = 1; }
int main() { return 0; }
