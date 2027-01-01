// internal functions that nothing names are dropped, with unwind states or in a unit with file-scope asm
#ifdef CALLEE
extern "C" int printf(const char *, ...);
static int left;
void leave() { ++left; }
int count() { return left; }
#else
extern "C" int printf(const char *, ...);
void leave();
int count();
void missing();
__declspec(dllimport) extern bool missing_import;
asm("");
struct S { ~S() { leave(); } };
static void with_states() { S s; missing(); }
static void with_catch() { try { missing(); } catch (int) {} }
static bool reads() { return missing_import; }
static void used() { try { S s; throw 1; } catch (int) {} }
int main() {
    used();
    printf("%d\n", count());
    return 0;
}
#endif
