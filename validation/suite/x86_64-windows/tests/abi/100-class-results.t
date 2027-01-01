// A register-sized class returns in RAX only if it is a C++14-style aggregate with trivial destructor and copy assignment.
extern "C" int printf(const char*, ...);
struct Plain { int a, b; };
struct Ctor { int a, b; Ctor() : a(0), b(0) {} };
struct Private { int a; void set(int v) { b = v; } int get() const { return b; } private: int b; };
struct Base { int a; };
struct Derived : Base { int b; };
struct Assign { int a, b; Assign& operator=(const Assign& o) { a = o.a; b = o.b; return *this; } };
struct Dtor { int a; ~Dtor() {} };
struct Defaulted { int a; Defaulted() = default; };
extern "C" {
Plain plain(int v); Ctor ctor(int v); Private priv(int v); Derived derived(int v);
Assign assign(int v); Dtor dtor(int v); Defaulted defaulted(int v);
}
#ifdef CALLEE
Plain plain(int v) { return {v, v + 1}; }
Ctor ctor(int v) { Ctor r; r.a = v; r.b = v + 1; return r; }
Private priv(int v) { Private r; r.a = v; r.set(v + 1); return r; }
Derived derived(int v) { Derived r; r.a = v; r.b = v + 1; return r; }
Assign assign(int v) { Assign r; r.a = v; r.b = v + 1; return r; }
Dtor dtor(int v) { Dtor r; r.a = v; return r; }
Defaulted defaulted(int v) { Defaulted r; r.a = v; return r; }
#else
int main() {
  Plain p = plain(1); Ctor c = ctor(3); Private q = priv(5); Derived d = derived(7);
  Assign s = assign(9); Dtor t = dtor(11); Defaulted f = defaulted(12);
  printf("%d %d %d %d %d %d %d %d\n", p.a, p.b, c.a, c.b, q.a, q.get(), d.a, d.b);
  printf("%d %d %d %d\n", s.a, s.b, t.a, f.a);
  return 0;
}
#endif
