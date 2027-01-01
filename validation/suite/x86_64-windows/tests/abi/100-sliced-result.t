// A class returned by slicing a bigger one, through the hidden pointer after `this`.
extern "C" int printf(const char*, ...);
struct Packed { unsigned char type = 1; const void* payload = nullptr; Packed() = default; explicit operator bool() const { return type != 0; } };
struct View : Packed { using Packed::Packed; View() = default; View(const char* p, unsigned char t) { type = t; payload = p; } const char* name() const { return (const char*)payload; } };
template <class T> struct Iter : T {
    const void* end = nullptr;
    Iter() = default;
    Iter(const T& first, const void* e) : T(first), end(e) {}
    Iter& operator++() { const char* p = (const char*)this->payload; while (*p) p++; p++; *(T*)this = p >= (const char*)end ? T() : T(p, 2); if (p >= (const char*)end) this->type = 0; return *this; }
    explicit operator bool() const { return this->type != 0; }
};
using ViewIter = Iter<View>;
struct Str { const char* data; int length; bool equals(const char* o) const; };
struct Finder {
    Finder(const char* f, const ViewIter& in) : format(f), fields(in) {}
    View find(Str name, int hint = -1);
    View checked(Str name, int hint = -1);
    const char* format; const ViewIter fields; ViewIter it{fields}; int index{0};
};
#ifdef CALLEE
bool Str::equals(const char* o) const { for (int i = 0; i < length; i++) if (data[i] != o[i]) return false; return !o[length]; }
View Finder::find(Str name, int hint) {
    if (hint >= 0) {
        for (; index < hint && it; ++index, ++it) {}
        if (hint < index) { it = fields; for (index = 0; index < hint && it; ++index, ++it); }
        if (hint == index && name.equals(it.name())) return it;
    }
    const int prev = index;
    for (; it; ++index, ++it) if (name.equals(it.name())) return it;
    it = fields;
    for (index = 0; index < prev && it; ++index, ++it) if (name.equals(it.name())) return it;
    return View();
}
View Finder::checked(Str name, int hint) { View f = find(name, hint); if (!f) printf("missing %.*s\n", name.length, name.data); return f; }
#else
int main() {
    static const char text[] = "one\0two\0three";
    Finder f("fmt", ViewIter(View(text, 2), text + sizeof text));
    Str names[] = {{"one", 3}, {"three", 5}, {"two", 3}, {"four", 4}, {"one", 3}};
    int hints[] = {-1, 0, 2};
    for (Str s : names)
        for (int hint : hints) { View v = f.checked(s, hint); printf("%s %d %d\n", v ? v.name() : "-", v.type, f.index); }
}
#endif
