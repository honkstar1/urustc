// expect exit 0
int main(void)
{
#ifdef __DEC32_MANT_DIG__
    (void)sizeof(_Decimal32);
#endif
#ifdef __DEC64_MANT_DIG__
    (void)sizeof(_Decimal64);
#endif
#ifdef __DEC128_MANT_DIG__
    (void)sizeof(_Decimal128);
#endif
    return 0;
}
