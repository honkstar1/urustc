// The overloads of a virtual function share a place in the vftable: that of the name's first declaration in the class, of any kind.
extern "C" int printf(const char*, ...);
struct Base {
	virtual int start(int) = 0; virtual int record(const char*) = 0; virtual int record(const char*, int) = 0;
};
struct Using : Base {
	using Base::record; using Base::start;
	virtual int start(int a) override { return start(a, 1); }
	virtual int set(int) = 0;
	virtual int start(int, int) = 0;
	virtual int record(char*) = 0; virtual int record(char*, int) = 0;
	virtual int record(const char*) override { return 1; } virtual int record(const char*, int) override { return 2; }
};
struct Plain {
	int late() { return 0; } template<class T> int shaped(T) { return 0; } static int fixed() { return 0; }
	virtual int first() = 0; virtual int fixed(int) = 0; virtual int shaped(int, int) = 0; virtual int late(int) = 0; virtual int late(char*) = 0;
};
struct Nested {
	void other(); struct tag { int x; }; int field; enum { value }; typedef int alias;
	virtual int a() = 0; virtual int tag(int) = 0; virtual int b() = 0;
	void operator()(int); virtual int c() = 0; virtual int operator()() = 0; virtual int operator[](int) = 0;
};
template<class T> struct Shape : T {
	using T::start; using T::record; int count() { return 0; }
	virtual int grow(T*) = 0; virtual int count(int) = 0; virtual int record(T*) = 0; virtual int start(T*) = 0;
};
Using* make_using(); Plain* make_plain(); Nested* make_nested(); Shape<Base>* make_shape();
#ifdef CALLEE
struct U : Using { using Using::start; int set(int a) { return a + 10; } int start(int a, int b) { return a * 100 + b; } int record(char*) { return 3; } int record(char*, int) { return 4; } } u;
struct P : Plain { int first() { return 5; } int fixed(int) { return 6; } int shaped(int, int) { return 7; } int late(int) { return 8; } int late(char*) { return 9; } } p;
struct N : Nested { int a() { return 10; } int tag(int) { return 11; } int b() { return 12; } int c() { return 13; } int operator()() { return 14; } int operator[](int) { return 15; } } n;
struct S : Shape<Base> { int start(int) { return 16; } int record(const char*) { return 17; } int record(const char*, int) { return 18; }
	int grow(Base*) { return 19; } int count(int) { return 20; } int record(Base*) { return 21; } int start(Base*) { return 22; } } s;
Using* make_using() { return &u; } Plain* make_plain() { return &p; } Nested* make_nested() { return &n; } Shape<Base>* make_shape() { return &s; }
#else
int main()
{
	char text[] = "x"; const char* fixed = text;
	Using* u = make_using(); printf("%d %d %d %d %d %d %d\n", u->start(2), u->set(3), u->start(4, 5), u->record(text), u->record(text, 1), u->record(fixed), u->record(fixed, 1));
	Plain* p = make_plain(); printf("%d %d %d %d %d\n", p->first(), p->fixed(1), p->shaped(1, 2), p->late(1), p->late(text));
	Nested* n = make_nested(); printf("%d %d %d %d %d %d\n", n->a(), n->tag(1), n->b(), n->c(), (*n)(), (*n)[1]);
	Shape<Base>* s = make_shape(); Base* b = s; printf("%d %d %d %d %d %d %d\n", s->start(1), s->record(fixed), s->record(fixed, 1), s->grow(b), s->count(1), s->record(b), s->start(b));
}
#endif
