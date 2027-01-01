// Class-level dllimport and dllexport reach the members (urc's own names: urc with urc until the mangling is Microsoft's).
extern "C" {
int printf(const char*, ...);
void* __stdcall GetModuleHandleA(const char*);
void* __stdcall GetProcAddress(void*, const char*);
}
#ifdef CALLEE
struct __declspec(dllexport) Exported { static int count; static int get(); };
int Exported::count = 9;
int Exported::get() { return count + 1; }
#else
struct __declspec(dllimport) Exported { static int count; static int get(); };
static int* pointer = &Exported::count;
int main() {
    printf("%d %d %d\n", Exported::get(), Exported::count, *pointer);
    return 0;
}
#endif
