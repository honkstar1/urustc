// A pointer to a member function with a result in memory, direct and virtual: the thunk forwards the hidden pointer.
extern "C" int printf(const char*, ...);
// urc's vtables still name Itanium type information; define it where the linker wants it.
extern "C" __declspec(selectany) void* _ZTVN10__cxxabiv117__class_type_infoE[4] = {};
extern "C" __declspec(selectany) void* _ZTVN10__cxxabiv121__vmi_class_type_infoE[4] = {};
struct Big { long long x, y, z; };
struct R { long long r; virtual Big make(int k) { return {r, k, r + k}; } Big plain(int k) { return {k, r, k - r}; } };
using FR = Big (R::*)(int);
extern "C" { FR pickR(int i); }
#ifdef CALLEE
FR pickR(int i) { return i ? &R::make : &R::plain; }
#else
int main() {
  R r; r.r = 7;
  for (int i = 0; i < 2; ++i) { Big b = (r.*pickR(i))(3); Big d = ((&r)->*pickR(i))(4); printf("R %lld %lld %lld %lld\n", b.x, b.y, b.z, d.z); }
  return 0;
}
#endif
