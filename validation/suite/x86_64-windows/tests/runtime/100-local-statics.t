// Local statics made once by racing threads, start-up order and exit order; each half urc or clang.
extern "C" {
int printf(const char*, ...);
typedef unsigned long DWORD;
void* __stdcall CreateThread(void*, unsigned long long, DWORD(__stdcall*)(void*), void*, DWORD, DWORD*);
DWORD __stdcall WaitForSingleObject(void*, DWORD);
void __stdcall Sleep(DWORD);
int callee_value(int);
void callee_use();
}
struct Log { const char* name; Log(const char* n) : name(n) { printf("make %s\n", name); } ~Log() { printf("destroy %s\n", name); } };
#ifdef CALLEE
static Log callee_first("callee first");
static Log callee_second("callee second");
__attribute__((constructor(150))) static void early() { printf("callee priority 150\n"); }
static int made;
struct Slow { int v; Slow(int x) { Sleep(30); ++made; v = x; } };
extern "C" int callee_value(int x) { static Slow s(x); static int k = 7; return s.v + k + made * 100; }
extern "C" void callee_use() { static Log local("callee local"); }
#else
static Log caller_global("caller global");
static int calls;
struct Slow { Slow() { Sleep(30); ++calls; } int v = 5; };
static int caller_value() { static Slow s; return s.v + calls * 10; }
static DWORD __stdcall run(void*) { return (DWORD)(callee_value(3) * 1000 + caller_value()); }
int main() {
    void* t[4];
    for (auto& h : t) h = CreateThread(nullptr, 0, run, nullptr, 0, nullptr);
    for (auto h : t) WaitForSingleObject(h, 0xffffffff);
    printf("values %d %d\n", callee_value(9), caller_value());
    callee_use(); callee_use();
    static Log mine("caller local");
    printf("end of main\n");
    return 0;
}
#endif
