#include <cstdio>
#define DRIVER
#include "200-rounding-and-gather-encodings.t"

extern "C" const unsigned char encodings[];

int main()
{
#define NAME(text) text,
    static const char* const names[] = {INSTRUCTIONS(NAME)};
    const unsigned char* next = encodings;
    for (const char* name : names) {
        std::printf("%-45s", name);
        for (int left = *next++; left > 0; left--)
            std::printf(" %02x", *next++);
        std::printf("\n");
    }
    return 0;
}
