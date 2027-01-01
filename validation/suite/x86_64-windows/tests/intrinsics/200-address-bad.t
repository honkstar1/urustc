// An intrinsic has no address: "builtin functions must be directly called".
// flags: --target=x86_64-pc-windows-msvc -fms-extensions -c
extern "C" void __nop(void);
void (*address(void))(void) { return &__nop; }
