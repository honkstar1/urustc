# A product of two i128 needs only words: the product of the low words with
# both of its halves, and the low halves of two more products, which count for
# the high word of the result. @whole has three multiplications of i64 and one
# of i128 with two extended words, and no i128 goes through memory. In @scaled
# the constant has no high word, so one of the products is gone. @signed keeps
# two sign extensions, which back ends have an instruction for.
function @whole(%a : i128, %b : i128) -> i128 [no_inline=yes] {
  block ^entry:
    %product = binary mul i128 %a, %b
    return i128 %product
}

function @scaled(%a : i128) -> i128 [no_inline=yes] {
  block ^entry:
    %product = binary mul i128 %a, 1000000007
    return i128 %product
}

function @signed(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %x = convert sext i128 i64 %a
    %y = convert sext i128 i64 %b
    %product = binary mul i128 %x, %y
    %up = binary shr i128 %product, 64
    %high = convert trunc i64 i128 %up
    %low = convert trunc i64 i128 %product
    %both = binary xor i64 %high, %low
    return i64 %both
}

function @main() -> i32 [role=entry] {
  block ^entry:
    # (2^64 + 3) * (2^65 + 5) = 2^129 + 11 * 2^64 + 15, and 2^129 is too large.
    %a = call i128 @whole(18446744073709551619, 36893488147419103237)
    %right = binary add i128 202914184810805067776, 15
    %one = cmp eq i128 %a, %right
    %b = call i128 @scaled(18446744073709551617)
    %twice = binary shl i128 1000000007, 64
    %whole = binary or i128 %twice, 1000000007
    %two = cmp eq i128 %b, %whole
    %c = call i64 @signed(-3, 5)
    %three = cmp eq i64 %c, 14
    %x = select i32 %one, 10, 0
    %y = select i32 %two, 20, 0
    %z = select i32 %three, 12, 0
    %xy = binary add i32 %x, %y
    %status = binary add i32 %xy, %z
    return i32 %status
}
