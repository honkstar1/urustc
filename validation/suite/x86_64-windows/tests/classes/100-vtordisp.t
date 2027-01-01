// A class that overrides a virtual base's function and has a constructor or
// destructor keeps a vtordisp before that base, so a call made while the
// object is under construction finds the overrider through a base that has
// not reached its final place.
extern "C" int printf(const char*, ...);
struct Root { virtual int who() { return 1; } virtual int sum(int a) { return a; } virtual ~Root() {} int root = 10; };
int ask(Root& r);
struct Left : virtual Root { Left(); ~Left() override; int who() override; int left = 20; };
struct Right : virtual Root { Right(); ~Right() override; int sum(int a) override; int right = 30; };
struct Both : Left, Right { Both(); ~Both() override; int both = 40; };
struct Last : Both { Last(); ~Last() override; int who() override; int last = 50; };
Root* make_last();
#ifdef CALLEE
int ask(Root& r) { return r.who() * 1000 + r.sum(1); }
Left::Left() { printf("Left() %d\n", ask(*this)); }
Left::~Left() { printf("~Left() %d\n", ask(*this)); }
int Left::who() { return 2 + left; }
Both::Both() { printf("Both() %d\n", ask(*this)); }
Both::~Both() { printf("~Both() %d\n", ask(*this)); }
Root* make_last() { return new Last; }
#else
Right::Right() { printf("Right() %d\n", ask(*this)); }
Right::~Right() { printf("~Right() %d\n", ask(*this)); }
int Right::sum(int a) { return a + right; }
Last::Last() { printf("Last() %d\n", ask(*this)); }
Last::~Last() { printf("~Last() %d\n", ask(*this)); }
int Last::who() { return 4 + last; }
int main() {
  Root* r = make_last();
  printf("made %d\n", ask(*r));
  delete r;
  { Left l; printf("left %d\n", ask(l)); }
  { Right x; printf("right %d\n", ask(x)); }
  printf("sizes %d %d %d %d\n", (int)sizeof(Left), (int)sizeof(Right), (int)sizeof(Both), (int)sizeof(Last));
  return 0;
}
#endif
