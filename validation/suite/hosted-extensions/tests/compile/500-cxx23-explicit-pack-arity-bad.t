// One explicit pack element and no argument: expected "no viable function".
template<class... A> int f(A...) { return 2; }
int main() { return f<int>(); }
