// `__declspec` dllimport (data and functions), dllexport (/EXPORT) and selectany.
extern "C" {
int printf(const char*, ...);
void* __stdcall GetModuleHandleA(const char*);
void* __stdcall GetProcAddress(void*, const char*);
}
#ifdef CALLEE
#define IMPORT
#else
#define IMPORT __declspec(dllimport)
#endif
__declspec(selectany) int chosen = 5;
extern "C" __declspec(selectany) const int chosen_const = 6;
extern "C" {
IMPORT extern int imported_value;
IMPORT extern int imported_array[3];
IMPORT int imported_function(int);
int check_exports();
}
#ifdef CALLEE
extern "C" {
int imported_value = 11;
int imported_array[3] = {1, 2, 3};
int imported_function(int x) { return x + chosen + chosen_const; }
__declspec(dllexport) int exported_value = 42;
__declspec(dllexport) int exported_function(int x) { return x * 3; }
}
extern "C" int check_exports() {
    void* self = GetModuleHandleA(0);
    int (*f)(int) = (int (*)(int))GetProcAddress(self, "exported_function");
    int* v = (int*)GetProcAddress(self, "exported_value");
    return f && v ? f(*v) : -1;
}
#else
int* const address_of_value = &imported_value;
static int* element = &imported_array[2];
int main() {
    int (*function)(int) = imported_function;
    printf("%d %d %d\n", imported_value, imported_array[1], imported_function(1));
    printf("%d %d %d\n", function(2), *address_of_value, *element);
    imported_value += 1;
    printf("%d %d %d\n", *&imported_value, chosen, chosen_const);
    printf("%d\n", check_exports());
    return 0;
}
#endif
