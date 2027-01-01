// Member pointer sizes and alignments follow the class's Microsoft inheritance model.
struct A { int a; };
struct B { int b; };
struct Single : A {};
struct Multiple : A, B {};
struct Below : Multiple {};
struct Virtual : virtual A {};
struct Plain { int p; };
struct Polymorphic : Plain { virtual void f(); };
struct Unknown;

template<class C> using Data = int C::*;
template<class C> using Function = void (C::*)();

static_assert(sizeof(Data<Single>) == 4 && alignof(Data<Single>) == 4, "single data");
static_assert(sizeof(Function<Single>) == 8 && alignof(Function<Single>) == 8, "single function");
static_assert(sizeof(Data<Multiple>) == 4, "multiple data");
static_assert(sizeof(Function<Multiple>) == 16, "multiple function");
static_assert(sizeof(Function<Below>) == 16, "multiple in a base");
static_assert(sizeof(Function<Polymorphic>) == 16, "vfptr over a plain base");
static_assert(sizeof(Data<Virtual>) == 8 && alignof(Data<Virtual>) == 4, "virtual data");
static_assert(sizeof(Function<Virtual>) == 16, "virtual function");
static_assert(sizeof(Data<Unknown>) == 12 && alignof(Data<Unknown>) == 4, "unknown data");
static_assert(sizeof(Function<Unknown>) == 24 && alignof(Function<Unknown>) == 8, "unknown function");

struct Unknown { int late; };
static_assert(sizeof(Function<Unknown>) == 24, "the model stays as first used");

struct Itself {
    void (Itself::*f)();
    int Itself::*d;
};
static_assert(sizeof(Itself) == 16, "inside its own definition");

template<class T> struct Box : A, T {};
static_assert(sizeof(Function<Box<B>>) == 16, "a specialization is instantiated");

int main() { return 0; }
