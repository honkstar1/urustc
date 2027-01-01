extern "C" {
int quoted_first();
int quoted_third();
int quoted_fourth();
int magnitude(int);
}

int main()
{
    if (quoted_first() != 41)
        return 1;
    if (quoted_third() != 141)
        return 2;
    if (quoted_fourth() != 7 + 7 + 41 + 1)
        return 3;
    return magnitude(-5) != 5 || magnitude(6) != 6 ? 4 : 0;
}
