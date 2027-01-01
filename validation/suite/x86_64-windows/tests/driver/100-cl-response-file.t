// The cl driver mode with a @file of nested, Windows-quoted options: /D with
// `#`, /I and /FI, a warning option and an unknown one. Compile only.
#ifndef FROM_NESTED
#error a nested response file was not read
#endif
#ifndef FORCED
#error /FI did not include the header
#endif
static_assert(VALUE == 7, "/DVALUE#7");
static_assert(sizeof(TEXT) == 4, "quoted definition");
static_assert(_MSC_VER == 1940, "-fms-compatibility-version");
int main() { return 0; }
