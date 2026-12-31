// Vectorize the signed dot product with a short sequence of packed operations.
extern "C" __attribute__((noinline))
int dot(const signed char *a, const signed char *b, unsigned long n, int sum)
{
    for (unsigned long i = 0; i < n; ++i)
        sum += a[i] * b[i];
    return sum;
}

int main()
{
    const signed char a[] = {-128, 2, 3, 4, 5, 6, 7, 8, -9};
    const signed char b[] = { -1, 2, 1, 0, 1, 0, 1, 2,  1};
    return dot(a, b, 7, 5) != 152 || dot(a, b, 8, 5) != 168
        || dot(a, b, 9, 5) != 159 || dot(0, 0, 0, 5) != 5;
}
