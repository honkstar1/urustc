# A sum is often wider than its numbers. To widen a part of a register until its
# lanes fit the sum leaves most of each register unused. Instead each two neighbors
# can add up in a lane of twice their width, and every round reads whole registers.
# `psadbw` adds eight bytes in one step, and the distance of a byte from zero is the
# byte. With its highest bit turned over, a signed byte is 128 more than before.
# `pmaddwd` with ones adds signed words in pairs. Where no such instruction exists,
# both halves of the register are widened and added to each other.
#
# A count of tests is a sum of ones. In @above the numbers have 32 bits and the
# count has 64. Each lane that passes keeps a one in its lowest byte, and `psadbw`
# adds these, too. @stored writes every sum on the way, which needs them one by one.
function @bytes(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u8 %p, %i
    %x = load u8 %at
    %wide = convert zext i64 u8 %x
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @signed_bytes(%p : ptr, %n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i8 %p, %i
    %x = load i8 %at
    %wide = convert sext i32 i8 %x
    %more = binary add i32 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i32 %sum
}

function @words(%p : ptr, %n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u16 %p, %i
    %x = load u16 %at
    %wide = convert zext i32 u16 %x
    %more = binary add i32 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i32 %sum
}

function @signed_words(%p : ptr, %n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i16 %p, %i
    %x = load i16 %at
    %wide = convert sext i32 i16 %x
    %more = binary add i32 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i32 %sum
}

function @long_words(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i16 %p, %i
    %x = load i16 %at
    %wide = convert sext i64 i16 %x
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @ints(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u32 %p, %i
    %x = load u32 %at
    %wide = convert zext i64 u32 %x
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @signed_ints(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i32 %p, %i
    %x = load i32 %at
    %wide = convert sext i64 i32 %x
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @above(%p : ptr, %n : i64, %limit : u32) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u32 %p, %i
    %x = load u32 %at
    %above = cmp ugt u32 %x, %limit
    %wide = convert zext i64 i32 %above
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @equal(%p : ptr, %n : i64, %limit : i16) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i16 %p, %i
    %x = load i16 %at
    %above = cmp eq i16 %x, %limit
    %wide = convert zext i32 i32 %above
    %more = binary add i32 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i32 %sum
}

function @stored(%p : ptr, %n : i64, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u8 %p, %i
    %x = load u8 %at
    %wide = convert zext i64 u8 %x
    %more = binary add i64 %sum, %wide
    %out = index i64 %to, %i
    store i64 %more, %out
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

# The same loops with one number at a time.
function @slow_bytes(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u8 %p, %i
    %x = load volatile u8 %at
    %wide = convert zext i64 u8 %x
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @slow_signed_bytes(%p : ptr, %n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i8 %p, %i
    %x = load volatile i8 %at
    %wide = convert sext i32 i8 %x
    %more = binary add i32 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i32 %sum
}

function @slow_words(%p : ptr, %n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u16 %p, %i
    %x = load volatile u16 %at
    %wide = convert zext i32 u16 %x
    %more = binary add i32 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i32 %sum
}

function @slow_signed_words(%p : ptr, %n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i16 %p, %i
    %x = load volatile i16 %at
    %wide = convert sext i32 i16 %x
    %more = binary add i32 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i32 %sum
}

function @slow_long_words(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i16 %p, %i
    %x = load volatile i16 %at
    %wide = convert sext i64 i16 %x
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @slow_ints(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u32 %p, %i
    %x = load volatile u32 %at
    %wide = convert zext i64 u32 %x
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @slow_signed_ints(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i32 %p, %i
    %x = load volatile i32 %at
    %wide = convert sext i64 i32 %x
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @slow_above(%p : ptr, %n : i64, %limit : u32) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u32 %p, %i
    %x = load volatile u32 %at
    %above = cmp ugt u32 %x, %limit
    %wide = convert zext i64 i32 %above
    %more = binary add i64 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @slow_equal(%p : ptr, %n : i64, %limit : i16) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i16 %p, %i
    %x = load volatile i16 %at
    %above = cmp eq i16 %x, %limit
    %wide = convert zext i32 i32 %above
    %more = binary add i32 %sum, %wide
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i32 %sum
}

function @right(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  slot $to : obj<1024x16>

  block ^entry:
    %to = addr $to
    %a0 = call i64 @bytes(%p, %n)
    %b0 = call i64 @slow_bytes(%p, %n)
    %c0 = cmp eq i64 %a0, %b0
    %d0 = binary and i64 1, %c0
    %a1 = call i32 @signed_bytes(%p, %n)
    %b1 = call i32 @slow_signed_bytes(%p, %n)
    %c1 = cmp eq i32 %a1, %b1
    %d1 = binary and i64 %d0, %c1
    %a2 = call i32 @words(%p, %n)
    %b2 = call i32 @slow_words(%p, %n)
    %c2 = cmp eq i32 %a2, %b2
    %d2 = binary and i64 %d1, %c2
    %a3 = call i32 @signed_words(%p, %n)
    %b3 = call i32 @slow_signed_words(%p, %n)
    %c3 = cmp eq i32 %a3, %b3
    %d3 = binary and i64 %d2, %c3
    %a4 = call i64 @long_words(%p, %n)
    %b4 = call i64 @slow_long_words(%p, %n)
    %c4 = cmp eq i64 %a4, %b4
    %d4 = binary and i64 %d3, %c4
    %a5 = call i64 @ints(%p, %n)
    %b5 = call i64 @slow_ints(%p, %n)
    %c5 = cmp eq i64 %a5, %b5
    %d5 = binary and i64 %d4, %c5
    %a6 = call i64 @signed_ints(%p, %n)
    %b6 = call i64 @slow_signed_ints(%p, %n)
    %c6 = cmp eq i64 %a6, %b6
    %d6 = binary and i64 %d5, %c6
    %a7 = call i64 @above(%p, %n, 2147483700)
    %b7 = call i64 @slow_above(%p, %n, 2147483700)
    %c7 = cmp eq i64 %a7, %b7
    %d7 = binary and i64 %d6, %c7
    %a8 = call i32 @equal(%p, %n, 77)
    %b8 = call i32 @slow_equal(%p, %n, 77)
    %c8 = cmp eq i32 %a8, %b8
    %d8 = binary and i64 %d7, %c8
    %a = call i64 @stored(%p, %n, %to)
    %b = call i64 @slow_bytes(%p, %n)
    %c = cmp eq i64 %a, %b
    %all = binary and i64 %d8, %c
    return i64 %all
}

function @main() -> i32 [role=entry] {
  slot $p : obj<512x16>

  block ^entry:
    %p = addr $p
    jump ^fill

  block ^fill:
    %k = phi i64 [^entry: 0, ^fill: %k1]
    %odd = binary mul i64 %k, 2654435761
    %mixed = binary ushr i64 %odd, 11
    %x = convert trunc i16 i64 %mixed
    # Every seventh word is the one that @equal looks for.
    %seventh = binary umod i64 %k, 7
    %word = select i16 %seventh, %x, 77
    %at = index i16 %p, %k
    store volatile i16 %word, %at
    %k1 = binary add i64 %k, 1
    %filling = cmp ult i64 %k1, 256
    branch %filling, ^fill, ^each

  block ^each:
    %n = phi i64 [^fill: 0, ^each: %n1]
    %good = phi i64 [^fill: 1, ^each: %good1]
    %one = call i64 @right(%p, %n)
    %good1 = binary and i64 %good, %one
    %n1 = binary add i64 %n, 1
    %more = cmp ule i64 %n1, 120
    branch %more, ^each, ^out

  block ^out:
    %ok = convert trunc i32 i64 %good1
    %status = select i32 %ok, 42, 1
    return i32 %status
}
