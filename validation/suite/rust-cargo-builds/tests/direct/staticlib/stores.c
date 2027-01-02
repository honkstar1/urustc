#include <stdio.h>

unsigned first_store(unsigned count);
unsigned second_store(unsigned count);

int main(void) {
    printf("%u\n", first_store(3));
    printf("%u\n", second_store(4));
    return 0;
}
