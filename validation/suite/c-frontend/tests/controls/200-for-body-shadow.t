// expect exit 0
int main(void)
{
    int sum = 0;
    for (int i = 0; i < 3; ++i) {
        sum += i;
        int i = 7;
        sum += i;
    }
    return sum != 24;
}
