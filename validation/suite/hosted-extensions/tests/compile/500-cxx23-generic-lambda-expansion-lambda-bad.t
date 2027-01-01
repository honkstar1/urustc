// A nested lambda's own pack stays unexpanded: an expression names an unexpanded parameter pack.
void use(int);
auto f = [](auto... values) {
    [](auto... own) { use(own); };
};
int main() { return 0; }
