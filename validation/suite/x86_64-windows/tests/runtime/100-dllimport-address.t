// The address of a dllimport variable is no constant in C++: a variable
// initialized with one is set at start-up through __imp_. The test defines
// the pointer that an import library would.
extern "C" int printf(const char *, ...);
extern "C" __declspec(dllimport) int value;

#ifdef CALLEE
extern "C" {
int real_value = 21;
int *__imp_value = &real_value;
}
#else
int *pointer = &value;
int &reference = value;
int main() {
    printf("%d %d\n", *pointer, reference);
    return 0;
}
#endif
