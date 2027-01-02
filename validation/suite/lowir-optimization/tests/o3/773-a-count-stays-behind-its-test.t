# `popcount` is an instruction that a processor of the target may lack, so a program
# asks for it first. Nothing in the loops changes the count. Still it stays behind
# the test of `has`: it may neither move in front of the loop nor become an operand
# of a `select`. The count of trailing zeros, which every processor has, may.
function @looped(%n : i64, %y : i64, %has : i1, %p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^each
  block ^each:
    %i = phi i64 [^entry: 0, ^next: %i1]
    %sum = phi i64 [^entry: 0, ^next: %sum1]
    %at = index i64 %p, %i
    %v = load volatile i64 %at
    branch %has, ^with, ^next
  block ^with:
    %c = unary popcount i64 %y
    jump ^next
  block ^next:
    %k = phi i64 [^each: 1000, ^with: %c]
    %a = binary add i64 %sum, %k
    %sum1 = binary add i64 %a, %v
    %i1 = binary add i64 %i, 1
    %more = cmp ult i64 %i1, %n
    branch %more, ^each, ^done
  block ^done:
    return i64 %sum1
}
function @chosen(%y : i64, %has : i1) -> i64 [no_inline=yes] {
  block ^entry:
    branch %has, ^with, ^join
  block ^with:
    %c = unary popcount i64 %y
    jump ^join
  block ^join:
    %k = phi i64 [^entry: 7, ^with: %c]
    return i64 %k
}
function @trailing(%y : i64, %has : i1) -> i64 [no_inline=yes] {
  block ^entry:
    branch %has, ^with, ^join
  block ^with:
    %c = unary ctz i64 %y
    jump ^join
  block ^join:
    %k = phi i64 [^entry: 7, ^with: %c]
    return i64 %k
}
function @main() -> i64 {
  slot $v : obj<24x8>
  block ^entry:
    %v = addr $v
    store i64 1, %v
    %v1 = index i64 %v, 1
    store i64 2, %v1
    %v2 = index i64 %v, 2
    store i64 3, %v2
    %a = call i64 @looped(3, 255, 1, %v)
    %b = call i64 @looped(3, 255, 0, %v)
    %c = call i64 @chosen(7, 1)
    %d = call i64 @chosen(7, 0)
    %e = call i64 @trailing(8, 1)
    %a1 = binary sub i64 %a, 30
    %b1 = binary sub i64 %b, 3006
    %c1 = binary sub i64 %c, 3
    %d1 = binary sub i64 %d, 7
    %e1 = binary sub i64 %e, 3
    %x = binary or i64 %a1, %b1
    %y = binary or i64 %c1, %d1
    %z = binary or i64 %x, %y
    %w = binary or i64 %z, %e1
    %bad = cmp ne i64 %w, 0
    return i64 %bad
}
