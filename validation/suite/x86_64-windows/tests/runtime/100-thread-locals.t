// Thread-locals: constant and dynamic initialization, destructors, inline, template and local ones, across the halves.
extern "C" {
int printf(const char*, ...);
typedef unsigned long DWORD;
void* __stdcall CreateThread(void*, unsigned long long, DWORD(__stdcall*)(void*), void*, DWORD, DWORD*);
DWORD __stdcall WaitForSingleObject(void*, DWORD);
int callee_sum(int);
int* callee_address();
}
// Made and destroyed objects of all threads.
extern "C" { inline int made = 0; inline int gone = 0; }
struct Obj { int v; Obj(int x) : v(x) { ++made; } ~Obj() { ++gone; } };
int number(int x);
extern "C" {
extern thread_local int plain;
extern thread_local Obj object;
extern thread_local char big[];
inline thread_local int shared_plain = 6;
inline thread_local Obj shared_object{8};
}
#ifdef CALLEE
int number(int x) { return x; }
extern "C" {
thread_local int plain = 3;
thread_local Obj object{number(4)};
thread_local char big[100000] = {1};
thread_local char far_zero[100000];
}
static thread_local int hidden = 11;
template <int N> struct Holder { static thread_local Obj member; };
template <int N> thread_local Obj Holder<N>::member{N};
static Obj& local() { static thread_local Obj one{number(20)}; return one; }
extern "C" int* callee_address() { return &plain; }
extern "C" int callee_sum(int add) {
    plain += add;
    far_zero[99999] += add;
    hidden += add;
    local().v += add;
    Holder<5>::member.v += add;
    shared_object.v += add;
    return plain + object.v * 10 + big[0] * 100 + far_zero[99999] * 1000 + hidden * 10000 + local().v * 100000 + Holder<5>::member.v * 1000000 + (shared_plain + shared_object.v) * 10000000;
}
#else
static thread_local Obj mine{30};
static DWORD __stdcall run(void* argument) {
    int add = (int)(long long)argument;
    object.v += add;
    big[99999] = (char)add;
    shared_plain += add;
    int first = callee_sum(add);
    printf("thread %d: %d %d\n", add, first, callee_sum(0));
    printf("  here %d %d %d %d %d\n", plain, object.v, big[99999], shared_plain + shared_object.v, mine.v);
    printf("  same address %d, other from main %d\n", callee_address() == &plain, &plain != nullptr);
    return 0;
}
int main() {
    for (int i = 1; i <= 2; ++i) {
        void* t = CreateThread(nullptr, 0, run, (void*)(long long)i, 0, nullptr);
        WaitForSingleObject(t, 0xffffffff);
        printf("made %d gone %d\n", made, gone);
    }
    run((void*)7);
    printf("main made %d\n", made);
    return 0;
}
#endif
