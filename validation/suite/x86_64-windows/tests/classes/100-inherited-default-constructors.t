// A defaulted constructor that only a derived class's using-declaration reaches still constructs its bases and members.
inline void* operator new(decltype(sizeof 0), void* p) noexcept { return p; }
extern "C" int printf(const char*, ...);
template<int N> struct Bits { int words[N]; int* heap; int count; int max; constexpr Bits() : heap(nullptr), count(0), max(N * 32) {} };
template<class D, class C> struct Holder { protected: Holder() = default; explicit Holder(C&& c) : bits(c) {} public: C bits; };
template<class T, int N> struct Set : Holder<Set<T, N>, Bits<N>> {
  using Super = Holder<Set, Bits<N>>;
  Set() = default; Set(const Set&) = default; Set(Set&&) = default;
  explicit Set(int first) { this->bits.count = first; }
};
struct A; struct B; struct C;
struct Inherited : Set<A, 4> { using Set<A, 4>::Set; Inherited(const Set<A, 4>& o) : Set<A, 4>(o) {} };
struct Plain : Set<B, 4> {};
struct Member { Bits<2> bits; Member() = default; Member(int) {} };
struct FromMember : Member { using Member::Member; FromMember(const Member& o) : Member(o) {} };
struct Value { int v; Value() : v(41) {} };
struct Silent { Value value; int more = 1; };
struct FromSilent : Silent { using Silent::Silent; FromSilent(int n) { value.v = n; } };
struct NoDefault { NoDefault(int); };
struct Gone { NoDefault member; Gone() = default; Gone(int n) : member(n) {} };
struct FromGone : Gone { using Gone::Gone; FromGone(const Gone& g) : Gone(g) {} };
template<class T> concept Defaults = requires { T(); };
static_assert(Defaults<FromSilent> && Defaults<Inherited> && !Defaults<FromGone>);
struct Twice : Inherited { using Inherited::Inherited; Twice(const char*) {} };
Inherited make(int n);
template<class T> int sum() { alignas(8) char raw[sizeof(T)]; for (char& c : raw) c = (char)0xcc; T* p = new (raw) T; return p->bits.count + p->bits.max + (p->bits.heap == nullptr); }
#ifdef CALLEE
Inherited make(int n) { Inherited s; s.bits.count += n; return s; }
#else
int main() {
  Inherited s = make(3);
  printf("make %d %d %d\n", s.bits.count, s.bits.max, s.bits.heap == nullptr);
  printf("inherited %d\n", sum<Inherited>());
  printf("plain %d\n", sum<Plain>());
  printf("member %d\n", sum<FromMember>());
  FromSilent quiet; printf("silent %d %d\n", quiet.value.v, quiet.more);
  printf("twice %d\n", sum<Twice>());
  printf("first %d\n", Inherited(7).bits.count + Inherited(7).bits.max);
}
#endif
