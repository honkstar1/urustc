# Two shifts in opposite directions whose counts add up to the width are one
# rotate. A processor takes the count modulo the width, so the masks that keep
# each count below it need no instruction. A count of zero leaves the value.
function @left8(%x : u8, %n : u32) -> u8 [no_inline=yes] {
  block ^entry:
    %small = convert trunc u8 u32 %n
    %up = binary and u8 %small, 7
    %rest = binary sub u8 8, %up
    %down = binary and u8 %rest, 7
    %high = binary shl u8 %x, %up
    %low = binary ushr u8 %x, %down
    %r = binary or u8 %high, %low
    return u8 %r
}
function @right16(%x : u16, %n : u32) -> u16 [no_inline=yes] {
  block ^entry:
    %small = convert trunc u16 u32 %n
    %down = binary and u16 %small, 15
    %rest = unary neg u16 %down
    %up = binary and u16 %rest, 15
    %low = binary ushr u16 %x, %down
    %high = binary shl u16 %x, %up
    %r = binary or u16 %low, %high
    return u16 %r
}
function @left32(%x : u32, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %up = binary and u32 %n, 31
    %rest = binary sub u32 32, %up
    %down = binary and u32 %rest, 31
    %high = binary shl u32 %x, %up
    %low = binary ushr u32 %x, %down
    %r = binary or u32 %high, %low
    return u32 %r
}
function @right64(%x : i64, %n : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %wide = convert zext i64 u32 %n
    %down = binary and i64 %wide, 63
    %rest = binary sub i64 64, %down
    %up = binary and i64 %rest, 63
    %low = binary ushr i64 %x, %down
    %high = binary shl i64 %x, %up
    %r = binary or i64 %low, %high
    return i64 %r
}
# The count is one byte in memory. What follows it belongs to others.
function @count_in_memory(%x : i64, %at : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %n = load u8 %at
    %wide = convert zext i64 u8 %n
    %up = binary and i64 %wide, 63
    %rest = binary sub i64 64, %up
    %down = binary and i64 %rest, 63
    %high = binary shl i64 %x, %up
    %low = binary ushr i64 %x, %down
    %r = binary or i64 %high, %low
    return i64 %r
}
# The value and its count are needed again after the rotate.
function @both_live(%x : u32, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %up = binary and u32 %n, 31
    %rest = binary sub u32 32, %up
    %down = binary and u32 %rest, 31
    %high = binary shl u32 %x, %up
    %low = binary ushr u32 %x, %down
    %r = binary or u32 %high, %low
    %s = binary add u32 %r, %x
    %t = binary xor u32 %s, %n
    return u32 %t
}
# Controls. A byte is shifted in 32 bits, so a count of 9 moves every bit out
# of it, where a rotate by 9 is one by 1.
function @count_past_the_byte(%x : u8, %n : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %rest = binary sub u8 8, %n
    %down = binary and u8 %rest, 7
    %high = binary shl u8 %x, %n
    %low = binary ushr u8 %x, %down
    %r = binary or u8 %high, %low
    return u8 %r
}
# The counts add up to 31.
function @one_short(%x : u32, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %up = binary and u32 %n, 31
    %rest = binary sub u32 31, %up
    %down = binary and u32 %rest, 31
    %high = binary shl u32 %x, %up
    %low = binary ushr u32 %x, %down
    %r = binary or u32 %high, %low
    return u32 %r
}
# With a count of zero both shifts give the value, and their sum is twice it.
function @sum(%x : u32, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %up = binary and u32 %n, 31
    %rest = binary sub u32 32, %up
    %down = binary and u32 %rest, 31
    %high = binary shl u32 %x, %up
    %low = binary ushr u32 %x, %down
    %r = binary add u32 %high, %low
    return u32 %r
}
# Two values, as in a shift over the border of two words.
function @two_words(%x : u32, %y : u32, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %up = binary and u32 %n, 31
    %rest = binary sub u32 32, %up
    %down = binary and u32 %rest, 31
    %high = binary shl u32 %x, %up
    %low = binary ushr u32 %y, %down
    %r = binary or u32 %high, %low
    return u32 %r
}

function @main() -> i64 {
  slot $counts : obj<16x8>
  block ^entry:
    %at = addr $counts
    store i64 -248, %at
    %a0 = call u8 @left8(129, 0)
    %wa0 = cmp ne u8 %a0, 129
    %a1 = call u8 @left8(129, 9)
    %wa1 = cmp ne u8 %a1, 3
    %b0 = call u16 @right16(32769, 16)
    %wb0 = cmp ne u16 %b0, 32769
    %b1 = call u16 @right16(32769, 33)
    %wb1 = cmp ne u16 %b1, 49152
    %c0 = call u32 @left32(2147483649, 32)
    %wc0 = cmp ne u32 %c0, 2147483649
    %c1 = call u32 @left32(2147483649, 4)
    %wc1 = cmp ne u32 %c1, 24
    %d0 = call i64 @right64(81985529216486895, 64)
    %wd0 = cmp ne i64 %d0, 81985529216486895
    %d1 = call i64 @right64(81985529216486895, 4)
    %wd1 = cmp ne i64 %d1, -1147797409030816546
    %e = call i64 @count_in_memory(81985529216486895, %at)
    %we = cmp ne i64 %e, 2541551405711093505
    %f = call u32 @both_live(2147483649, 1)
    %wf = cmp ne u32 %f, 2147483653
    %g = call u8 @count_past_the_byte(129, 9)
    %wg = cmp ne u8 %g, 1
    %h = call u32 @one_short(2147483649, 1)
    %wh = cmp ne u32 %h, 2
    %i = call u32 @sum(3, 0)
    %wi = cmp ne u32 %i, 6
    %j = call u32 @two_words(1, 2147483648, 1)
    %wj = cmp ne u32 %j, 3
    %o0 = binary or i64 %wa0, %wa1
    %o1 = binary or i64 %wb0, %wb1
    %o2 = binary or i64 %wc0, %wc1
    %o3 = binary or i64 %wd0, %wd1
    %o4 = binary or i64 %we, %wf
    %o5 = binary or i64 %wg, %wh
    %o6 = binary or i64 %wi, %wj
    %p0 = binary or i64 %o0, %o1
    %p1 = binary or i64 %o2, %o3
    %p2 = binary or i64 %o4, %o5
    %q0 = binary or i64 %p0, %p1
    %q1 = binary or i64 %p2, %o6
    %wrong = binary or i64 %q0, %q1
    return i64 %wrong
}
