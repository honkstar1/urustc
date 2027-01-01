// Microsoft C takes a flexible array as a struct's only named member and anywhere in a union.
struct only { int values[]; };
union first { int values[]; };
union both { int values[]; char c; };
struct response { int count; union { long long wide[]; char narrow[]; } u; };
_Static_assert(sizeof(struct only) == 4, "only");
_Static_assert(sizeof(union first) == 4, "first");
_Static_assert(sizeof(union both) == 4, "both");
_Static_assert(sizeof(struct response) == 16, "response");
