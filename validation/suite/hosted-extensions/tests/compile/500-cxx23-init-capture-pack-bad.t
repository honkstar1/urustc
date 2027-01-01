// An init-capture pack's initializer must name a pack: expects "expands no parameter pack".
int f() {
    return [... x = 1] { return 0; }();
}
int main() { return f(); }
