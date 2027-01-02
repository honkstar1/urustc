static int the_static_counter;
int next_number() { return ++the_static_counter; }
static const int the_static_table[] = {3, 1, 4, 1, 5, 9, 2, 6};
int table_entry(int at) { return the_static_table[at & 7] + next_number(); }
struct Counted {
    Counted();
    ~Counted();
};
Counted the_first_object;
int the_started_value = next_number();
inline Counted the_inline_object;
const char *the_greeting() { return "hello, literal"; }
const wchar_t *the_wide_greeting() { return L"hello"; }
double the_scaled(double v) { return v * 3.5; }
float the_shifted(float v) { return v + 1.25f; }
