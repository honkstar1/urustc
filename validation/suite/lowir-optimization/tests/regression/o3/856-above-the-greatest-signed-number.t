# The numbers above the greatest signed one are those with the sign bit set, so
# an unsigned comparison with that limit asks for the sign. A comparison with
# zero needs no constant, and back ends can read its answer off the flags or
# test one bit. @above and @from are true for a set bit, @upto and @below for a
# clear one. @near has another limit and stays as it is.
function @above(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = cmp ugt i64 %x, 9223372036854775807
    return i64 %r
}

function @upto(%x : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %r = cmp ule i32 %x, 2147483647
    return i64 %r
}

function @below(%x : i8) -> i64 [no_inline=yes] {
  block ^entry:
    %r = cmp ult i8 %x, 128
    return i64 %r
}

function @from(%x : i16) -> i64 [no_inline=yes] {
  block ^entry:
    %r = cmp uge i16 %x, 32768
    return i64 %r
}

function @near(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = cmp ugt i64 %x, 9223372036854775806
    return i64 %r
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %r0 = call i64 @above(-1)
    %r1 = call i64 @above(9223372036854775807)
    %s1 = binary xor i64 %r1, 1
    %r2 = call i64 @above(-9223372036854775808)
    %r3 = call i64 @upto(2147483647)
    %r4 = call i64 @upto(-2147483648)
    %s4 = binary xor i64 %r4, 1
    %r5 = call i64 @upto(0)
    %r6 = call i64 @below(127)
    %r7 = call i64 @below(-128)
    %s7 = binary xor i64 %r7, 1
    %r8 = call i64 @below(-1)
    %s8 = binary xor i64 %r8, 1
    %r9 = call i64 @from(-32768)
    %r10 = call i64 @from(32767)
    %s10 = binary xor i64 %r10, 1
    %r11 = call i64 @from(0)
    %s11 = binary xor i64 %r11, 1
    %r12 = call i64 @near(9223372036854775807)
    %r13 = call i64 @near(9223372036854775806)
    %s13 = binary xor i64 %r13, 1
    %r14 = call i64 @near(-1)
    %a1 = binary and i64 %r0, %s1
    %a2 = binary and i64 %a1, %r2
    %a3 = binary and i64 %a2, %r3
    %a4 = binary and i64 %a3, %s4
    %a5 = binary and i64 %a4, %r5
    %a6 = binary and i64 %a5, %r6
    %a7 = binary and i64 %a6, %s7
    %a8 = binary and i64 %a7, %s8
    %a9 = binary and i64 %a8, %r9
    %a10 = binary and i64 %a9, %s10
    %a11 = binary and i64 %a10, %s11
    %a12 = binary and i64 %a11, %r12
    %a13 = binary and i64 %a12, %s13
    %a14 = binary and i64 %a13, %r14
    %ok = convert trunc i32 i64 %a14
    %status = select i32 %ok, 42, 1
    return i32 %status
}
