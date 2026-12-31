# A search tests its bound once for four elements if all four are below it. An
# index of 64 bits has no wider register for "the bound less four", so a bound
# that is smaller must not wrap around.
global @a : obj<32x4> = {
  u32 1
  u32 0
  u32 5
  u32 1
  u32 0
  u32 7
  u32 1
  u32 1
}
global @b : obj<32x4> = {
  u32 9
  u32 3
  u32 9
  u32 9
  u32 3
  u32 9
  u32 3
  u32 9
}
function @below(%a : ptr, %b : ptr, %n : i64, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %none = cmp eq i64 %n, 0
    branch %none, ^miss, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %pa = index u32 %a, %i
    %va = load u32 %pa
    %set = cmp ne u32 %va, 0
    branch %set, ^guard, ^latch
  block ^guard:
    %pb = index u32 %b, %i
    %vb = load u32 %pb
    %same = cmp eq u32 %vb, %key
    branch %same, ^hit, ^latch
  block ^latch:
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %n
    branch %more, ^loop, ^miss
  block ^hit:
    return i32 1
  block ^miss:
    return i32 0
}
# The first element is looked at whatever the bound is, and the bound can be
# the least number there is.
function @signed(%a : ptr, %b : ptr, %n : i64, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %pa = index u32 %a, %i
    %va = load u32 %pa
    %set = cmp ne u32 %va, 0
    branch %set, ^guard, ^latch
  block ^guard:
    %pb = index u32 %b, %i
    %vb = load u32 %pb
    %same = cmp eq u32 %vb, %key
    branch %same, ^hit, ^latch
  block ^latch:
    %next = binary add i64 %i, 1
    %more = cmp lt i64 %next, %n
    branch %more, ^loop, ^miss
  block ^hit:
    return i32 1
  block ^miss:
    return i32 0
}
# The bound itself is searched too.
function @up_to(%a : ptr, %b : ptr, %n : i64, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %pa = index u32 %a, %i
    %va = load u32 %pa
    %set = cmp ne u32 %va, 0
    branch %set, ^guard, ^latch
  block ^guard:
    %pb = index u32 %b, %i
    %vb = load u32 %pb
    %same = cmp eq u32 %vb, %key
    branch %same, ^hit, ^latch
  block ^latch:
    %next = binary add i64 %i, 1
    %more = cmp ule i64 %next, %n
    branch %more, ^loop, ^miss
  block ^hit:
    return i32 1
  block ^miss:
    return i32 0
}
# Only the element at 6 is set and equal to 3.
function @main() -> i32 {
  block ^entry:
    %a = addr @a
    %b = addr @b
    %r0 = call i32 @below(%a, %b, 0, 3)
    %r1 = call i32 @below(%a, %b, 3, 3)
    %r2 = call i32 @below(%a, %b, 6, 3)
    %r3 = call i32 @below(%a, %b, 7, 3)
    %r4 = call i32 @below(%a, %b, -1, 3)
    %s0 = call i32 @signed(%a, %b, -9223372036854775808, 3)
    %s1 = call i32 @signed(%a, %b, -9223372036854775805, 3)
    %s2 = call i32 @signed(%a, %b, 6, 3)
    %s3 = call i32 @signed(%a, %b, 7, 3)
    %s4 = call i32 @signed(%a, %b, 9223372036854775807, 3)
    %t0 = call i32 @up_to(%a, %b, 2, 3)
    %t1 = call i32 @up_to(%a, %b, 5, 3)
    %t2 = call i32 @up_to(%a, %b, 6, 3)
    %t3 = call i32 @up_to(%a, %b, -2, 3)
    %found0 = binary and i32 %r3, %r4
    %found1 = binary and i32 %s3, %s4
    %found2 = binary and i32 %t2, %t3
    %found3 = binary and i32 %found0, %found1
    %found = binary and i32 %found3, %found2
    %extra0 = binary or i32 %r0, %r1
    %extra1 = binary or i32 %r2, %s0
    %extra2 = binary or i32 %s1, %s2
    %extra3 = binary or i32 %t0, %t1
    %extra4 = binary or i32 %extra0, %extra1
    %extra5 = binary or i32 %extra2, %extra3
    %extra = binary or i32 %extra4, %extra5
    %missed = binary xor i32 %found, 1
    %wrong = binary or i32 %missed, %extra
    return i32 %wrong
}
