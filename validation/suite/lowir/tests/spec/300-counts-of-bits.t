# The zeros of a zero are as many as the type has bits.
function @words(%x : u32, %y : i32) -> u32 {
  block ^entry:
    %ones = unary popcount u32 %x
    %below = unary tzcnt u32 %x
    %above = unary lzcnt i32 %y
    %some = binary add u32 %ones, %below
    %all = binary add u32 %some, %above
    return u32 %all
}

function @long(%x : i64) -> i64 {
  block ^entry:
    %below = unary tzcnt i64 %x
    %above = unary lzcnt i64 %x
    %sum = binary add i64 %below, %above
    return i64 %sum
}
