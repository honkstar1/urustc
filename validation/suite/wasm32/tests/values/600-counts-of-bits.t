target wasm32 1

# Each operation is one instruction, and no test for a zero stands in front of it.
# The three counts share a number: ones, zeros above and zeros below.
function @word(%x : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %ones = unary popcount u32 %x
    %above = unary lzcnt u32 %x
    %below = unary tzcnt u32 %x
    %a = binary mul u32 %ones, 10000
    %b = binary mul u32 %above, 100
    %ab = binary add u32 %a, %b
    %abc = binary add u32 %ab, %below
    return i32 %abc
}

function @long(%x : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %ones = unary popcount i64 %x
    %above = unary lzcnt i64 %x
    %below = unary tzcnt i64 %x
    %a = binary mul i64 %ones, 10000
    %b = binary mul i64 %above, 100
    %ab = binary add i64 %a, %b
    %abc = binary add i64 %ab, %below
    %n = convert trunc i32 i64 %abc
    return i32 %n
}

# The optimizer knows the counts of a constant.
function @constant() -> i32 {
  block ^entry:
    %above = unary lzcnt u32 0
    %below = unary tzcnt i64 0
    %n = convert trunc u32 i64 %below
    %sum = binary add u32 %above, %n
    return i32 %sum
}
