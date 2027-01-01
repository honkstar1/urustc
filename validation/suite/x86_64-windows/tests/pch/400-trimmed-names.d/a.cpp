struct T { int t; };
using U = T*;
namespace N {
enum V { Local = 3, Block, W };
struct Outer::Inner { T held; };
Outer::Inner* Outer::make(int) const { static Inner inner{{value}}; return &inner; }
}
template<class Element> Element Box<Element>::get(Element fallback) const {
  return item ? item : fallback;
}
int main() {
  U pointer = nullptr;
  T(*call)(U) = nullptr;
  Box<int> box{HEADER_LIMIT};
  N::Outer outer{N::W};
  Check<char> ok;
  (void)ok;
  if (pointer || call) return 1;
  int sum = box.get(1) + int(box.as<long>()) + twice_of(1) + N::locals(1, 2);
  return sum + outer.make(0)->held.t == 40 + 40 + 2 + 4 + 5 ? 0 : 2;
}
