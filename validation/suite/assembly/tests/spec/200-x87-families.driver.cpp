#include <cstring>

extern "C" void asm_x87_environment(void*, const double*, double*);
extern "C" void asm_x87_functions(const double*, double*);
extern "C" void asm_x87_select(const double*, const double*, double*);
extern "C" void asm_x87_integers(const int*, long long*);
extern "C" void asm_x87_reversed(const double*, double*);
extern "C" void asm_x87_reversed_att(const double*, double*);
extern "C" const unsigned char* asm_x87_waits();

int main()
{
    // The rounding of the saved environment is changed and restored.
    unsigned char environment[28];
    double fraction = 2.75, rounded = 0;
    asm_x87_environment(environment, &fraction, &rounded);
    if (rounded != 2)
        return 1;

    // The root as a float, and pi / (pi / 4).
    double square = 6.25, results[2] = {0, 0};
    float root = 0;
    asm_x87_functions(&square, results);
    std::memcpy(&root, results, sizeof root);
    if (root != 2.5f || results[1] != 4)
        return 2;

    double low = -3, high = 8, larger = 0;
    asm_x87_select(&low, &high, &larger);
    if (larger != 8)
        return 3;
    asm_x87_select(&high, &low, &larger);
    if (larger != 8)
        return 4;

    // (12 + 100000) * 12, of which a word keeps nothing.
    int values[2] = {12, 100000};
    long long numbers[4] = {0, 0, 0, 0};
    const unsigned char decimal[10] = {0x44, 0x01, 0x20, 0x01};
    asm_x87_integers(values, numbers);
    if ((numbers[0] & 0xffffffff) != 1200144 || (numbers[0] >> 32) != 0x8000
        || numbers[1] != 1200144 || std::memcmp(numbers + 2, decimal, 10) != 0)
        return 5;

    // 20 / 4 = 5, then 5 - 4 and 5 - 4 - 4. AT&T has the reversed names for
    // the results that don't go to the top.
    double operands[2] = {4, 20}, intel[2], att[2];
    asm_x87_reversed(operands, intel);
    asm_x87_reversed_att(operands, att);
    if (intel[0] != 1 || intel[1] != -3)
        return 6;
    if (att[0] != 1 || att[1] != -3)
        return 7;

    // The wait stands before the prefixes of the store.
    const unsigned char code[] = {0x9b, 0x67, 0xd9, 0x38, 0x9b, 0x64, 0x41,
                                  0xd9, 0x30, 0x9b, 0xdb, 0xe2};
    return std::memcmp(asm_x87_waits(), code, sizeof code) != 0 ? 8 : 0;
}
