# The product of two numbers has up to twice their width, and the sum of the products
# is often as wide. Multiply whole registers and make the sums in the lanes that the
# products need anyway.
#
# Bytes become words, and `pmaddwd` multiplies those and adds each two products. They
# fit: a byte and a signed byte make at most 32640 on either side of zero, and two
# bytes make 65025, of which two still fit in 32 bits. `pmullw` has the lower half of
# the product of two words, and `pmulhw` or `pmulhuw` the upper half. `pmuludq`
# multiplies each second number of 32 bits. So shift the others down and multiply
# again. For signed ones this is `pmuldq`, which needs more than SSE2; without it the
# loop stays as it is. In @squares both factors are the same register.

assembly @identify att none 1 0 1 6 {
operand i32 -1 0 2 0 0 {
 alternative 1 0 -1 {
group (eax:0)
}
}
operand i32 -1 1 2 0 0 {
 alternative 1 0 -1 {
group (r10d:0)
}
}
operand i32 -1 2 2 0 0 {
 alternative 1 0 -1 {
group (ecx:0)
}
}
operand i32 -1 3 2 0 0 {
 alternative 1 0 -1 {
group (edx:0)
}
}
operand i32 4 -1 1 0 0 {
 alternative 0 0 0 {
}
}
operand i32 5 -1 1 0 0 {
 alternative 0 0 2 {
}
}
text "xchgq %rbx, %r10; cpuid; xchgq %rbx, %r10"
}

function @has_avx2() -> i1 [no_inline=yes] {
  slot $a : i32
  slot $b : i32
  slot $c : i32
  slot $d : i32
  block ^entry:
    %pa = addr $a
    %pb = addr $b
    %pc = addr $c
    %pd = addr $d
    asm @identify(%pa, %pb, %pc, %pd, 0, 0)
    %leaves = load i32 %pa
    %seven = cmp uge i32 %leaves, 7
    branch %seven, ^ask, ^no
  block ^ask:
    asm @identify(%pa, %pb, %pc, %pd, 1, 0)
    %one = load i32 %pc
    %saved = binary and i32 %one, 134221824
    %all = cmp eq i32 %saved, 134221824
    asm @identify(%pa, %pb, %pc, %pd, 7, 0)
    %extended = load i32 %pb
    %bit = binary and i32 %extended, 32
    %there = cmp ne i32 %bit, 0
    %both = select i1 %all, %there, 0
    return i1 %both
  block ^no:
    return i1 0
}

function @bytes(%p : ptr, %q : ptr, %n : i64) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi u32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u8 %p, %i
    %x = load u8 %at
    %bt = index u8 %q, %i
    %y = load u8 %bt
    %a = convert zext u32 u8 %x
    %b = convert zext u32 u8 %y
    %product = binary mul u32 %a, %b
    %more = binary add u32 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return u32 %sum
}

function @signed_bytes(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i8 %p, %i
    %x = load i8 %at
    %bt = index i8 %q, %i
    %y = load i8 %bt
    %a = convert sext i64 i8 %x
    %b = convert sext i64 i8 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @mixed_bytes(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %bt = index i8 %q, %i
    %y = load i8 %bt
    %a = convert zext i64 u8 %x
    %b = convert sext i64 i8 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @words(%p : ptr, %q : ptr, %n : i64) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi u32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u16 %p, %i
    %x = load u16 %at
    %bt = index u16 %q, %i
    %y = load u16 %bt
    %a = convert zext u32 u16 %x
    %b = convert zext u32 u16 %y
    %product = binary mul u32 %a, %b
    %more = binary add u32 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return u32 %sum
}

function @long_words(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %bt = index i16 %q, %i
    %y = load i16 %bt
    %a = convert sext i64 i16 %x
    %b = convert sext i64 i16 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @ints(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %bt = index u32 %q, %i
    %y = load u32 %bt
    %a = convert zext i64 u32 %x
    %b = convert zext i64 u32 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @signed_ints(%p : ptr, %q : ptr, %n : i64) -> i64 [avx2=yes, no_inline=yes] {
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
    %bt = index i32 %q, %i
    %y = load i32 %bt
    %a = convert sext i64 i32 %x
    %b = convert sext i64 i32 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @unsupported(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %bt = index i32 %q, %i
    %y = load i32 %bt
    %a = convert sext i64 i32 %x
    %b = convert sext i64 i32 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @squares(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %a = convert zext i64 u32 %x
    %product = binary mul i64 %a, %a
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @two_sums(%p : ptr, %q : ptr, %n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %only = phi i32 [^entry: 0, ^next: %most]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i16 %p, %i
    %x = load i16 %at
    %bt = index i16 %q, %i
    %y = load i16 %bt
    %a = convert sext i32 i16 %x
    %b = convert sext i32 i16 %y
    %product = binary mul i32 %a, %b
    %more = binary add i32 %sum, %product
    %most = binary add i32 %only, %a
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    %both = binary mul i32 %only, 3
    %result = binary xor i32 %both, %sum
    return i32 %result
}

# The same loops with one number at a time.
function @slow_two_sums(%p : ptr, %q : ptr, %n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i32 [^entry: 5, ^next: %more]
    %only = phi i32 [^entry: 0, ^next: %most]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i16 %p, %i
    %x = load volatile i16 %at
    %bt = index i16 %q, %i
    %y = load volatile i16 %bt
    %a = convert sext i32 i16 %x
    %b = convert sext i32 i16 %y
    %product = binary mul i32 %a, %b
    %more = binary add i32 %sum, %product
    %most = binary add i32 %only, %a
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    %both = binary mul i32 %only, 3
    %result = binary xor i32 %both, %sum
    return i32 %result
}

function @slow_bytes(%p : ptr, %q : ptr, %n : i64) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi u32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u8 %p, %i
    %x = load volatile u8 %at
    %bt = index u8 %q, %i
    %y = load volatile u8 %bt
    %a = convert zext u32 u8 %x
    %b = convert zext u32 u8 %y
    %product = binary mul u32 %a, %b
    %more = binary add u32 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return u32 %sum
}

function @slow_signed_bytes(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi i64 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index i8 %p, %i
    %x = load volatile i8 %at
    %bt = index i8 %q, %i
    %y = load volatile i8 %bt
    %a = convert sext i64 i8 %x
    %b = convert sext i64 i8 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @slow_mixed_bytes(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %bt = index i8 %q, %i
    %y = load volatile i8 %bt
    %a = convert zext i64 u8 %x
    %b = convert sext i64 i8 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @slow_words(%p : ptr, %q : ptr, %n : i64) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %sum = phi u32 [^entry: 5, ^next: %more]
    %some = cmp ult i64 %i, %n
    branch %some, ^next, ^out

  block ^next:
    %at = index u16 %p, %i
    %x = load volatile u16 %at
    %bt = index u16 %q, %i
    %y = load volatile u16 %bt
    %a = convert zext u32 u16 %x
    %b = convert zext u32 u16 %y
    %product = binary mul u32 %a, %b
    %more = binary add u32 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return u32 %sum
}

function @slow_long_words(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %bt = index i16 %q, %i
    %y = load volatile i16 %bt
    %a = convert sext i64 i16 %x
    %b = convert sext i64 i16 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @slow_ints(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %bt = index u32 %q, %i
    %y = load volatile u32 %bt
    %a = convert zext i64 u32 %x
    %b = convert zext i64 u32 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @slow_signed_ints(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %bt = index i32 %q, %i
    %y = load volatile i32 %bt
    %a = convert sext i64 i32 %x
    %b = convert sext i64 i32 %y
    %product = binary mul i64 %a, %b
    %more = binary add i64 %sum, %product
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    return i64 %sum
}

function @right(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a0 = call u32 @bytes(%p, %q, %n)
    %b0 = call u32 @slow_bytes(%p, %q, %n)
    %c0 = cmp eq u32 %a0, %b0
    %d0 = binary and i64 1, %c0
    %a1 = call i64 @signed_bytes(%p, %q, %n)
    %b1 = call i64 @slow_signed_bytes(%p, %q, %n)
    %c1 = cmp eq i64 %a1, %b1
    %d1 = binary and i64 %d0, %c1
    %a2 = call i64 @mixed_bytes(%p, %q, %n)
    %b2 = call i64 @slow_mixed_bytes(%p, %q, %n)
    %c2 = cmp eq i64 %a2, %b2
    %d2 = binary and i64 %d1, %c2
    %a3 = call u32 @words(%p, %q, %n)
    %b3 = call u32 @slow_words(%p, %q, %n)
    %c3 = cmp eq u32 %a3, %b3
    %d3 = binary and i64 %d2, %c3
    %a4 = call i64 @long_words(%p, %q, %n)
    %b4 = call i64 @slow_long_words(%p, %q, %n)
    %c4 = cmp eq i64 %a4, %b4
    %d4 = binary and i64 %d3, %c4
    %a5 = call i64 @ints(%p, %q, %n)
    %b5 = call i64 @slow_ints(%p, %q, %n)
    %c5 = cmp eq i64 %a5, %b5
    %d5 = binary and i64 %d4, %c5
    %a = call i64 @unsupported(%p, %q, %n)
    %b = call i64 @slow_signed_ints(%p, %q, %n)
    %c = cmp eq i64 %a, %b
    %d = binary and i64 %d5, %c
    %e = call i64 @squares(%p, %n)
    %f = call i64 @slow_ints(%p, %p, %n)
    %g = cmp eq i64 %e, %f
    %r = call i32 @two_sums(%p, %q, %n)
    %s = call i32 @slow_two_sums(%p, %q, %n)
    %t = cmp eq i32 %r, %s
    %u = binary and i64 %d, %t
    %all = binary and i64 %u, %g
    %ready = call i1 @has_avx2()
    branch %ready, ^wide, ^out

  block ^wide:
    %h = call i64 @signed_ints(%p, %q, %n)
    %same = cmp eq i64 %h, %b
    %both = binary and i64 %all, %same
    return i64 %both

  block ^out:
    return i64 %all
}

function @main() -> i32 [role=entry] {
  slot $p : obj<512x16>
  slot $q : obj<512x16>

  block ^entry:
    %p = addr $p
    %q = addr $q
    jump ^fill

  block ^fill:
    %k = phi i64 [^entry: 0, ^fill: %k1]
    %odd = binary mul i64 %k, 2654435761
    %mixed = binary ushr i64 %odd, 11
    %x = convert trunc i16 i64 %mixed
    %shifted = binary ushr i64 %odd, 7
    %y = convert trunc i16 i64 %shifted
    # Some of the largest and smallest numbers of each type beside each other.
    %group = binary umod i64 %k, 16
    %low = cmp ult i64 %group, 4
    %lowest = select i16 %low, 32896, %x
    %high = cmp ugt i64 %group, 11
    %word = select i16 %high, 65535, %lowest
    %at = index i16 %p, %k
    store volatile i16 %word, %at
    %same = cmp ult i64 %k, 128
    %other = select i16 %same, %word, %y
    %bt = index i16 %q, %k
    store volatile i16 %other, %bt
    %k1 = binary add i64 %k, 1
    %filling = cmp ult i64 %k1, 256
    branch %filling, ^fill, ^each

  block ^each:
    %n = phi i64 [^fill: 0, ^each: %n1]
    %good = phi i64 [^fill: 1, ^each: %good1]
    %one = call i64 @right(%p, %q, %n)
    %good1 = binary and i64 %good, %one
    %n1 = binary add i64 %n, 1
    %more = cmp ule i64 %n1, 120
    branch %more, ^each, ^out

  block ^out:
    %ok = convert trunc i32 i64 %good1
    %status = select i32 %ok, 42, 1
    return i32 %status
}
