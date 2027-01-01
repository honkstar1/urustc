// A member with satisfied constraints is still instantiated: expected a "no viable" error.
struct Head { static constexpr bool alone = true; };
void make(int);
template<class H> struct Composite { static void create() requires (H::alone); };
template<class H> void Composite<H>::create() requires (H::alone) { make(); }
template struct Composite<Head>;
int main() { return 0; }
