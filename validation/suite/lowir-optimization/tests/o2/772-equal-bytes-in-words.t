# Whether up to 64 bytes are equal is the `or` of a few words that should be
# zero. Which side is greater is another question.
declare function @memcmp(%a : ptr, %b : ptr, %n : i64) -> i32 [unwind=no, linkage=c]

function @equal_17(%a : ptr, %b : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 17)
    %same = cmp eq i32 %order, 0
    return i64 %same
}
function @equal_24(%a : ptr, %b : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 24)
    %same = cmp eq i32 %order, 0
    return i64 %same
}
function @equal_31(%a : ptr, %b : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 31)
    %same = cmp eq i32 %order, 0
    return i64 %same
}
function @equal_64(%a : ptr, %b : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 64)
    %same = cmp eq i32 %order, 0
    return i64 %same
}
# Two tests, and one of them is somewhere else.
function @twice(%a : ptr, %b : ptr, %p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 40)
    %other = cmp ne i32 %order, 0
    branch %other, ^change, ^end
  block ^change:
    store i64 7, %p
    jump ^end
  block ^end:
    %same = cmp eq i32 %order, 0
    return i64 %same
}
# Controls: one byte more, and an order.
function @equal_65(%a : ptr, %b : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 65)
    %same = cmp eq i32 %order, 0
    return i64 %same
}
function @less_32(%a : ptr, %b : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 32)
    %less = cmp lt i32 %order, 0
    return i64 %less
}
# Each byte in turn differs, and each answer has to change at its length.
function @main() -> i32 {
  slot $a : obj<72x8>
  slot $b : obj<72x8>
  slot $p : i64
  block ^entry:
    %a = addr $a
    %b = addr $b
    %p = addr $p
    jump ^fill
  block ^fill:
    %i = phi i64 [^entry: 0, ^fill: %i1]
    %ai = index u8 %a, %i
    %bi = index u8 %b, %i
    %v = convert trunc u8 i64 %i
    store u8 %v, %ai
    store u8 %v, %bi
    %i1 = binary add i64 %i, 1
    %filling = cmp ult i64 %i1, 72
    branch %filling, ^fill, ^each
  block ^each:
    %k = phi i64 [^fill: 0, ^each: %k1]
    %wrong = phi i64 [^fill: 0, ^each: %wrong1]
    %bk = index u8 %b, %k
    %old = load u8 %bk
    %new = binary add u8 %old, 128
    store u8 %new, %bk
    %r17 = call i64 @equal_17(%a, %b)
    %w17 = cmp uge i64 %k, 17
    %x17 = binary xor i64 %r17, %w17
    %r24 = call i64 @equal_24(%a, %b)
    %w24 = cmp uge i64 %k, 24
    %x24 = binary xor i64 %r24, %w24
    %r31 = call i64 @equal_31(%a, %b)
    %w31 = cmp uge i64 %k, 31
    %x31 = binary xor i64 %r31, %w31
    %r64 = call i64 @equal_64(%a, %b)
    %w64 = cmp uge i64 %k, 64
    %x64 = binary xor i64 %r64, %w64
    %r40 = call i64 @twice(%a, %b, %p)
    %w40 = cmp uge i64 %k, 40
    %x40 = binary xor i64 %r40, %w40
    %r65 = call i64 @equal_65(%a, %b)
    %w65 = cmp uge i64 %k, 65
    %x65 = binary xor i64 %r65, %w65
    %r32 = call i64 @less_32(%a, %b)
    %w32 = cmp ult i64 %k, 32
    %x32 = binary xor i64 %r32, %w32
    store u8 %old, %bk
    %o1 = binary or i64 %x17, %x24
    %o2 = binary or i64 %x31, %x64
    %o3 = binary or i64 %x40, %x65
    %o4 = binary or i64 %o1, %o2
    %o5 = binary or i64 %o3, %x32
    %o6 = binary or i64 %o4, %o5
    %wrong1 = binary or i64 %wrong, %o6
    %k1 = binary add i64 %k, 1
    %going = cmp ult i64 %k1, 72
    branch %going, ^each, ^done
  block ^done:
    %result = convert trunc i32 i64 %wrong1
    return i32 %result
}
