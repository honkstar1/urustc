// A class's pack and a member template's pack expanded together need one length: no viable function.
template<class... Ts> struct L {};
template<class... Rest> struct Types {
    template<class... O> L<decltype(Rest() + O())...> direct(L<O...>);
};

int main() {
    Types<char, long> t;
    t.direct(L<short>{});
    return 0;
}
