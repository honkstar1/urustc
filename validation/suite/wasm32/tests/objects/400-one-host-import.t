// Two objects name the same function of the host by symbols of their own.
// The module imports it once, and both calls and the pointer reach it.
extern "C" {
int first_add(int) __attribute__((import_module("host"), import_name("add")));
int first_next(int) __attribute__((import_module("host"), import_name("next")));
int other(int value);

__attribute__((export_name("both"))) int both(int value) { return first_add(value) * 1000 + other(value); }
__attribute__((export_name("counted"))) int counted(int value) { return first_next(value); }
}
