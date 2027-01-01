// A pure virtual slot holds the runtime's `_purecall`, which calls the handler.
// Each half keeps its objects to itself, as the vtable layouts differ.
extern "C" int printf(const char *, ...);
extern "C" void exit(int);
typedef void (*handler)();
extern "C" handler _set_purecall_handler(handler);
extern "C" void callee_run();

#ifdef CALLEE
struct Base {
    Base() { enter(); }
    __declspec(noinline) void enter() { go(); }
    virtual void go() = 0;
};
struct Derived : Base { void go() override {} };
extern "C" void callee_run() { Derived d; }
#else
static void pure() {
    printf("pure virtual call\n");
    exit(0);
}
int main() {
    _set_purecall_handler(pure);
    callee_run();
    return 1;
}
#endif
