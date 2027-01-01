// Constant evaluation reads a std::initializer_list declared as two pointers, as Microsoft's library has it.
namespace std {
template <class E> class initializer_list {
  const E* first; const E* last;
 public:
  constexpr const E* begin() const { return first; }
  constexpr const E* end() const { return last; }
};
}
constexpr int sum(std::initializer_list<int> l) {
  int s = 0;
  for (int v : l) s = s * 10 + v;
  return s;
}
static_assert(sum({1, 2, 3}) == 123 && sum({}) == 0);
