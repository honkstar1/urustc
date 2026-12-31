// An inlined choice of references can be read as a choice of values
// when neither candidate has changed since the comparison.
template<class T> const T &lower(const T &a, const T &b) { return b < a ? b : a; }
template<class T> const T &upper(const T &a, const T &b) { return a < b ? b : a; }

extern "C" __attribute__((noinline)) int clamp(int x, int limit)
{
    return lower(upper(x, 0), limit);
}

extern "C" __attribute__((noinline)) float bounds(float a, float b, float limit)
{
    return lower(limit, upper(a, b));
}

extern "C" __attribute__((noinline)) int changed(int x, int y, int z)
{
    const int &old = upper(x, y);
    x = z;
    return old;
}

int main()
{
    return clamp(-2, 7) != 0 || clamp(2, 7) != 2 || clamp(9, 7) != 7
        || bounds(2, 4, 5) != 4 || bounds(9, 3, 4) != 4
        || changed(4, 3, 8) != 8 || changed(2, 5, 8) != 5;
}
