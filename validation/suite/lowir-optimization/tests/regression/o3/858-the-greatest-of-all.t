# The greatest of many numbers is the greatest of the greatest in each lane. An
# x86-64 processor without AVX2 has the operation for unsigned bytes and for
# signed numbers of 16 bits. A number with its highest bit turned over keeps its
# place in the order of the other kind, so @unsigned_words turns the bit over
# before and after. For 32 bits there is a comparison of signed numbers, which
# chooses each lane (@ints). @ends keeps the least and the greatest in one loop.
# @running stores each new greatest value, and @place keeps where it is. Both read
# what one round has found out by itself, and stay as they are. @pairs stores the
# greater of two numbers of 64 bits and may use AVX2, which can compare those. A
# comparison of 32-bit lanes says nothing about them.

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

function @bytes(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %up]
    %most = phi u8 [^entry: 0, ^loop: %next]
    %at = index u8 %p, %i
    %x = load u8 %at
    %above = cmp ugt u8 %x, %most
    %next = select u8 %above, %x, %most
    %up = binary add i64 %i, 1
    %more = cmp ult i64 %up, %n
    branch %more, ^loop, ^out

  block ^out:
    %wide = convert zext i64 u8 %next
    return i64 %wide
}

function @words(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %up]
    %least = phi i16 [^entry: 32767, ^loop: %next]
    %at = index i16 %p, %i
    %x = load i16 %at
    %below = cmp le i16 %least, %x
    %next = select i16 %below, %least, %x
    %up = binary add i64 %i, 1
    %more = cmp ult i64 %up, %n
    branch %more, ^loop, ^out

  block ^out:
    %wide = convert sext i64 i16 %next
    return i64 %wide
}

function @unsigned_words(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %up]
    %most = phi u16 [^entry: 0, ^loop: %next]
    %at = index u16 %p, %i
    %x = load u16 %at
    %below = cmp ult u16 %most, %x
    %next = select u16 %below, %x, %most
    %up = binary add i64 %i, 1
    %more = cmp ult i64 %up, %n
    branch %more, ^loop, ^out

  block ^out:
    %wide = convert zext i64 u16 %next
    return i64 %wide
}

function @ints(%p : ptr, %n : i64, %start : i32) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %up]
    %most = phi i32 [^entry: %start, ^loop: %next]
    %at = index i32 %p, %i
    %x = load i32 %at
    %below = cmp lt i32 %x, %most
    %next = select i32 %below, %most, %x
    %up = binary add i64 %i, 1
    %more = cmp ult i64 %up, %n
    branch %more, ^loop, ^out

  block ^out:
    %wide = convert sext i64 i32 %next
    return i64 %wide
}

function @ends(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %up]
    %least = phi u32 [^entry: 4294967295, ^loop: %low]
    %most = phi u32 [^entry: 0, ^loop: %high]
    %at = index u32 %p, %i
    %x = load u32 %at
    %below = cmp ult u32 %x, %least
    %low = select u32 %below, %x, %least
    %above = cmp ugt u32 %x, %most
    %high = select u32 %above, %x, %most
    %up = binary add i64 %i, 1
    %more = cmp ult i64 %up, %n
    branch %more, ^loop, ^out

  block ^out:
    %a = convert zext i64 u32 %low
    %b = convert zext i64 u32 %high
    %d = binary sub i64 %b, %a
    return i64 %d
}

function @running(%p : ptr, %n : i64, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %up]
    %most = phi i32 [^entry: -100, ^loop: %next]
    %at = index i32 %p, %i
    %x = load i32 %at
    %above = cmp gt i32 %x, %most
    %next = select i32 %above, %x, %most
    %out = index i32 %to, %i
    store i32 %next, %out
    %up = binary add i64 %i, 1
    %more = cmp ult i64 %up, %n
    branch %more, ^loop, ^done

  block ^done:
    %wide = convert sext i64 i32 %next
    return i64 %wide
}

function @place(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %up]
    %most = phi i32 [^entry: -100, ^loop: %next]
    %where = phi i64 [^entry: -1, ^loop: %here]
    %at = index i32 %p, %i
    %x = load i32 %at
    %above = cmp gt i32 %x, %most
    %next = select i32 %above, %x, %most
    %here = select i64 %above, %i, %where
    %up = binary add i64 %i, 1
    %more = cmp ult i64 %up, %n
    branch %more, ^loop, ^out

  block ^out:
    return i64 %here
}

function @pairs(%p : ptr, %q : ptr, %to : ptr, %n : i64) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %up]
    %a = index i64 %p, %i
    %x = load i64 %a
    %b = index i64 %q, %i
    %y = load i64 %b
    %above = cmp ugt i64 %x, %y
    %most = select i64 %above, %x, %y
    %c = index i64 %to, %i
    store i64 %most, %c
    %up = binary add i64 %i, 1
    %more = cmp ult i64 %up, %n
    branch %more, ^loop, ^out

  block ^out:
    return void
}

# In each of eight pairs one number has the greater upper half, and the other one
# the greater lower half. A processor without AVX2 cannot run @pairs.
function @right_pairs() -> i64 [no_inline=yes] {
  slot $p : obj<64x16>
  slot $q : obj<64x16>
  slot $t : obj<64x16>

  block ^entry:
    %p = addr $p
    %q = addr $q
    %t = addr $t
    %ready = call i1 @has_avx2()
    branch %ready, ^fill, ^skip

  block ^skip:
    return i64 1

  block ^fill:
    %k = phi i64 [^entry: 0, ^fill: %k1]
    %odd = binary and i64 %k, 1
    %high = binary shl i64 %odd, 32
    %low = select i64 %odd, 5, 20
    %x = binary add i64 %high, %low
    %a = index i64 %p, %k
    store volatile i64 %x, %a
    %high1 = binary sub i64 4294967296, %high
    %low1 = select i64 %odd, 20, 5
    %y = binary add i64 %high1, %low1
    %b = index i64 %q, %k
    store volatile i64 %y, %b
    %k1 = binary add i64 %k, 1
    %filling = cmp ult i64 %k1, 8
    branch %filling, ^fill, ^ask

  block ^ask:
    call void @pairs(%p, %q, %t, 8)
    jump ^check

  block ^check:
    %c = phi i64 [^ask: 0, ^check: %c1]
    %good = phi i64 [^ask: 1, ^check: %good1]
    %at = index i64 %t, %c
    %got = load volatile i64 %at
    %same = cmp eq i64 %got, 4294967301
    %good1 = binary and i64 %good, %same
    %c1 = binary add i64 %c, 1
    %checking = cmp ult i64 %c1, 8
    branch %checking, ^check, ^out

  block ^out:
    return i64 %good1
}

# Each array has numbers around the middle of its order, and one at the end of it,
# as the %where-th of %n.
function @right(%n : i64, %where : i64) -> i64 [no_inline=yes] {
  slot $b : obj<160x16>
  slot $w : obj<160x16>
  slot $u : obj<160x16>
  slot $i : obj<320x16>
  slot $e : obj<320x16>
  slot $r : obj<320x16>

  block ^entry:
    %b = addr $b
    %w = addr $w
    %u = addr $u
    %i = addr $i
    %e = addr $e
    %r = addr $r
    jump ^fill

  block ^fill:
    %k = phi i64 [^entry: 0, ^fill: %k1]
    %far = binary mul i64 %k, 37
    %mixed = binary and i64 %far, 63
    %b1 = binary add i64 %mixed, 100
    %b2 = convert trunc u8 i64 %b1
    %b3 = index u8 %b, %k
    store volatile u8 %b2, %b3
    %w1 = binary sub i64 %mixed, 32
    %w2 = convert trunc i16 i64 %w1
    %w3 = index i16 %w, %k
    store volatile i16 %w2, %w3
    %u1 = binary add i64 %mixed, 32736
    %u2 = convert trunc u16 i64 %u1
    %u3 = index u16 %u, %k
    store volatile u16 %u2, %u3
    %i2 = convert trunc i32 i64 %w1
    %i3 = index i32 %i, %k
    store volatile i32 %i2, %i3
    %e1 = binary add i64 %mixed, 2147483616
    %e2 = convert trunc u32 i64 %e1
    %e3 = index u32 %e, %k
    store volatile u32 %e2, %e3
    %k1 = binary add i64 %k, 1
    %filling = cmp ult i64 %k1, %n
    branch %filling, ^fill, ^ask

  block ^ask:
    %b4 = index u8 %b, %where
    store volatile u8 250, %b4
    %w4 = index i16 %w, %where
    store volatile i16 -30000, %w4
    %u4 = index u16 %u, %where
    store volatile u16 65000, %u4
    %i4 = index i32 %i, %where
    store volatile i32 2000000000, %i4
    %e4 = index u32 %e, %where
    store volatile u32 4294967290, %e4
    %after = binary add i64 %where, 1
    %inside = cmp ult i64 %after, %n
    %beside = select i64 %inside, %after, 0
    %e5 = index u32 %e, %beside
    store volatile u32 5, %e5
    %b6 = call i64 @bytes(%b, %n)
    %b7 = cmp eq i64 %b6, 250
    %w6 = call i64 @words(%w, %n)
    %w7 = cmp eq i64 %w6, -30000
    %u6 = call i64 @unsigned_words(%u, %n)
    %u7 = cmp eq i64 %u6, 65000
    %i6 = call i64 @ints(%i, %n, -2147483648)
    %i7 = cmp eq i64 %i6, 2000000000
    %i8 = call i64 @ints(%i, %n, 2000000001)
    %i9 = cmp eq i64 %i8, 2000000001
    %e6 = call i64 @ends(%e, %n)
    %e7 = cmp eq i64 %e6, 4294967285
    %r6 = call i64 @running(%i, %n, %r)
    %r7 = cmp eq i64 %r6, 2000000000
    %p6 = call i64 @place(%i, %n)
    %p7 = cmp eq i64 %p6, %where
    %a0 = binary and i64 %b7, %w7
    %a1 = binary and i64 %a0, %u7
    %a2 = binary and i64 %a1, %i7
    %a3 = binary and i64 %a2, %i9
    %a4 = binary and i64 %a3, %e7
    %a5 = binary and i64 %a4, %r7
    %a6 = binary and i64 %a5, %p7
    return i64 %a6
}

function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^size

  block ^size:
    %n = phi i64 [^entry: 2, ^grow: %n1]
    %good = phi i64 [^entry: 1, ^grow: %good1]
    jump ^each

  block ^each:
    %k = phi i64 [^size: 0, ^each: %k1]
    %so = phi i64 [^size: %good, ^each: %good1]
    %one = call i64 @right(%n, %k)
    %good1 = binary and i64 %so, %one
    %k1 = binary add i64 %k, 1
    %more = cmp ult i64 %k1, %n
    branch %more, ^each, ^grow

  block ^grow:
    %n1 = binary add i64 %n, 7
    %larger = cmp ult i64 %n1, 75
    branch %larger, ^size, ^out

  block ^out:
    %pairs = call i64 @right_pairs()
    %all = binary and i64 %good1, %pairs
    %ok = convert trunc i32 i64 %all
    %status = select i32 %ok, 42, 1
    return i32 %status
}
