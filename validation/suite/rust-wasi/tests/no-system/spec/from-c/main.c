unsigned digits(unsigned count);
unsigned four_times(unsigned number);

unsigned twice(unsigned number) { return 2 * number; }

__attribute__((export_name("both"))) unsigned both(unsigned number) {
    return digits(number) * 1000 + four_times(number);
}
