// A lambda body naming an outer pack that nothing expands: an expression names an unexpanded parameter pack.
void use(int);
auto f = [](auto... values) {
    [&] { [&] { use(values); }(); }();
};
int main() { return 0; }
