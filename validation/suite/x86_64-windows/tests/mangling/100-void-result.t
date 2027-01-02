// The qualifiers of a `void` result are not part of a name; `__FUNCSIG__` still shows them.
extern "C" int printf(const char*, ...);
struct S {
    const void member(int v);
    static volatile void shared(int v);
};
const void function(int v);
template<class T> const void specialized(T v);
extern const void (*pointer)(int);
#ifdef CALLEE
const void S::member(int v) { printf("member %d\n", v); }
volatile void S::shared(int v) { printf("shared %d\n", v); }
const void function(int v) { printf("function %d\n%s\n", v, __FUNCSIG__); }
template<class T> const void specialized(T v) { printf("specialized %d\n", v); }
template const void specialized<int>(int);
const void (*pointer)(int) = function;
#else
int main() {
    S s;
    s.member(1);
    S::shared(2);
    function(3);
    specialized(4);
    pointer(5);
    return 0;
}
#endif
