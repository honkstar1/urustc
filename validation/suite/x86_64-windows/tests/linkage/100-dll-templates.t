// `__declspec` dllimport and dllexport on templates and on members of class templates.
extern "C" {
int printf(const char*, ...);
void* __stdcall GetModuleHandleA(const char*);
void* __stdcall GetProcAddress(void*, const char*);
}
#ifdef CALLEE
#define API __declspec(dllexport)
#else
#define API __declspec(dllimport)
#endif
template <typename T> __declspec(noinline) API T function_template(T value);
template <typename T> struct Plain {
    API static int counter;
    API T member(T value);
    T unexported(T value) { return value; }
};
template <typename T> struct API Whole {
    T member(T value);
    static int counter;
    template <int N> T nested(T value);
};
// An instantiation gives the attribute to one member, or to a class.
template <int N> struct Outer {
    struct Inner { int grow(int value); };
};
template <int N> int Outer<N>::Inner::grow(int value) { return value + N; }
template <typename T> struct Late { T get(); };
template <typename T> T Late<T>::get() { return 21; }
API extern int variable;
extern "C" int check_exports();
#ifdef CALLEE
template <typename T> T function_template(T value) { return value * 2; }
template <typename T> int Plain<T>::counter = 3;
template <typename T> T Plain<T>::member(T value) { return value + counter++; }
template <typename T> T Whole<T>::member(T value) { return value - counter++; }
template <typename T> int Whole<T>::counter = 4;
template int function_template<int>(int);
template double function_template<double>(double);
template struct Plain<int>;
template struct Whole<int>;
template API int Outer<3>::Inner::grow(int);
template struct API Late<int>;
int variable = 77;
int check_exports() {
    void* self = GetModuleHandleA(0);
    const char* names[] = {"??$function_template@H@@YAHH@Z", "??$function_template@N@@YANN@Z",
                           "?member@?$Plain@H@@QEAAHH@Z", "?counter@?$Plain@H@@2HA",
                           "?unexported@?$Plain@H@@QEAAHH@Z", "?member@?$Whole@H@@QEAAHH@Z",
                           "?counter@?$Whole@H@@2HA", "?grow@Inner@?$Outer@$02@@QEAAHH@Z",
                           "?get@?$Late@H@@QEAAHXZ", "?variable@@3HA"};
    int found = 0;
    for (int i = 0; i < 10; ++i)
        if (GetProcAddress(self, names[i])) found |= 1 << i;
    return found;
}
#else
int& reference = variable;
extern template struct Whole<int>;
extern template API int Outer<3>::Inner::grow(int);
extern template struct API Late<int>;
int main() {
    int (*pointer)(int) = function_template<int>;
    printf("%d %g %d\n", function_template(4), function_template(1.5), pointer(8));
    Plain<int> plain;
    Whole<int> whole;
    int first = plain.member(1), second = whole.member(10);
    printf("%d %d %d\n", first, plain.unexported(9), Plain<int>::counter);
    printf("%d %d\n", second, Whole<int>::counter);
    printf("%d %d %d\n", Outer<3>::Inner().grow(4), Late<int>().get(), reference);
    printf("%d\n", check_exports());
}
#endif
