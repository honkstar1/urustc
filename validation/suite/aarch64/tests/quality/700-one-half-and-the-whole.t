function @size_first(%text : i128, %n : i64) -> i64 [linkage=c, binding=strong, no_inline=yes] {
  block ^entry:
    %upper = binary ushr i128 %text, 64
    %size = convert trunc i64 i128 %upper
    %short = cmp ult i64 %size, %n
    branch %short, ^none, ^some
  block ^none:
    return i64 0
  block ^some:
    %r = call i64 @last(%text)
    return i64 %r
}
function @passed_on(%x : i64, %text : i128) -> i64 [linkage=c, binding=strong, no_inline=yes] {
  block ^entry:
    %a = call i64 @last(%text)
    %r = binary add i64 %a, %x
    return i64 %r
}
function @returned(%text : i128) -> i64 [linkage=c, binding=strong, no_inline=yes] {
  block ^entry:
    %rest = call i128 @behind_first(%text)
    %start = convert trunc i64 i128 %rest
    %null = cmp eq i64 %start, 0
    branch %null, ^none, ^some
  block ^none:
    return i64 0
  block ^some:
    %r = call i64 @last(%rest)
    return i64 %r
}
function @multiplied(%text : i128) -> i64 [linkage=c, binding=strong, no_inline=yes] {
  block ^entry:
    %square = binary mul i128 %text, %text
    %upper = binary ushr i128 %square, 64
    %high = convert trunc i64 i128 %upper
    %low = convert trunc i64 i128 %text
    %r = binary add i64 %high, %low
    return i64 %r
}
function @last(%text : i128) -> i64 [linkage=c, binding=strong, no_inline=yes] {
  block ^entry:
    %start = convert trunc i64 i128 %text
    %p = copy ptr %start
    %upper = binary ushr i128 %text, 64
    %size = convert trunc i64 i128 %upper
    %end = index i8 %p, %size
    %at = index i8 %end, -1
    %c = load u8 %at
    %r = convert zext i64 u8 %c
    return i64 %r
}
function @behind_first(%text : i128) -> i128 [linkage=c, binding=strong, no_inline=yes] {
  block ^entry:
    %start = convert trunc i64 i128 %text
    %upper = binary ushr i128 %text, 64
    %size = convert trunc i64 i128 %upper
    %next = binary add i64 %start, 1
    %less = binary sub i64 %size, 1
    %a = convert zext i128 i64 %next
    %b = convert zext i128 i64 %less
    %c = binary shl i128 %b, 64
    %r = binary or i128 %a, %c
    return i128 %r
}
