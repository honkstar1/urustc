// The linker takes one of several `__declspec(selectany)` definitions, also
// of one that `__declspec(allocate)` or `#pragma data_seg` places in a named
// section. Both halves define these.
extern "C" int printf(const char *, ...);

#pragma section(".build", read, write)
#define ANY extern "C" __declspec(selectany)
ANY __declspec(allocate(".build")) char build_name[] = "name=7";
ANY __declspec(allocate(".build")) int build_number = 7;
ANY __declspec(allocate(".build")) int build_zero = 0;
// An address in such a section, and data that only one object has there.
ANY __declspec(allocate(".build")) const char *build_text = build_name;
#pragma data_seg(".build")
ANY int build_pragma = 9;
#pragma data_seg()
ANY int plain = 11;

template <class T> struct Count {
    __declspec(allocate(".build")) static int value;
};
template <class T> int Count<T>::value = sizeof(T);

extern "C" int callee_change();
extern "C" const void *callee_name();

#ifdef CALLEE
__declspec(allocate(".build")) int own = 1;
extern "C" int callee_change() {
    build_number += own;
    build_zero += 2;
    build_pragma += 3;
    plain += 4;
    Count<double>::value += 5;
    return build_text[5];
}
extern "C" const void *callee_name() { return build_name; }
#else
__declspec(allocate(".build")) int own_too = 1;
int main() {
    printf("%c", callee_change());
    printf(" %d %d %d %d %d\n", build_number, build_zero, build_pragma, plain,
           Count<double>::value);
    printf("%s %d\n", build_text, callee_name() == build_name && own_too);
    return 0;
}
#endif
