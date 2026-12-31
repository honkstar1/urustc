int dot(const signed char *a, const signed char *b, unsigned n)
{
    int sum = 0;
    for (unsigned i = 0; i < n; ++i)
        sum += a[i] * b[i];
    return sum;
}
