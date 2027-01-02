// Constant evaluation may allocate in any function that
// std::allocator<T>::allocate calls, as the Microsoft library does.
#ifdef CALLEE
typedef decltype(sizeof 0) size_t;
void* operator new(size_t);
void operator delete(void*) noexcept;
inline void* operator new(size_t, void* p) noexcept { return p; }

namespace std {
constexpr void* obtain(size_t bytes) { return ::operator new(bytes); }
constexpr void release(void* p) { ::operator delete(p); }

template <class T>
struct allocator {
  constexpr T* allocate(size_t n) { return static_cast<T*>(obtain(n * sizeof(T))); }
  constexpr void deallocate(T* p, size_t) { release(p); }
};

template <class T>
constexpr T* construct_at(T* p, const T& value) {
  return ::new (static_cast<void*>(p)) T(value);
}
}  // namespace std

constexpr int total(int n) {
  std::allocator<int> a;
  int* p = a.allocate(n);
  for (int i = 0; i < n; ++i) std::construct_at(p + i, i + 1);
  int sum = 0;
  for (int i = 0; i < n; ++i) sum += p[i];
  a.deallocate(p, n);
  return sum;
}

static_assert(total(4) == 10);
extern const int answer = total(10);
#else
extern "C" int printf(const char*, ...);
extern const int answer;

int main() { printf("%d\n", answer); }
#endif
