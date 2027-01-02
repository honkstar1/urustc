# The sixth argument has two words and no longer fits into the registers. The
# caller leaves it on the stack, above the frame of @last and @passed. Neither
# writes there, but the bytes have a value. @main returns 42.
function @last(%a : i64, %b : i64, %c : i64, %d : i64, %e : i64, %pair : i128) -> i128 [no_inline=yes] {
  block ^entry:
    return i128 %pair
}

function @passed(%a : i64, %b : i64, %c : i64, %d : i64, %e : i64, %pair : obj<16x8> [classes=integer_integer]) -> obj<16x8> [no_inline=yes, result_classes=integer_integer] {
  slot $copy : obj<16x8>

  block ^entry:
    copyobj 16x8 %pair, $copy
    return obj<16x8> $copy
}

function @main() -> i32 [role=entry] {
  slot $pair : obj<16x8>
  slot $result : obj<16x8>

  block ^entry:
    %both = call i128 @last(1, 2, 3, 4, 5, 73786976294838206469)
    %low = convert trunc i64 i128 %both
    %upper = binary ushr i128 %both, 64
    %high = convert trunc i64 i128 %upper
    %p = addr $pair
    store i64 21, %p
    %q = index i8 %p, 8
    store i64 7, %q
    %r = call obj<16x8> @passed(1, 2, 3, 4, 5, $pair)
    copyobj 16x8 %r, $result
    %s = addr $result
    %x = load i64 %s
    %t = index i8 %s, 8
    %y = load i64 %t
    %product = binary mul i64 %low, %high
    %sum = binary add i64 %product, %x
    %all = binary add i64 %sum, %y
    %less = binary sub i64 %all, 6
    %status = convert trunc i32 i64 %less
    return i32 %status
}
