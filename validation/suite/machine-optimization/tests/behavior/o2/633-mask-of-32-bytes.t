# A vector of 32 bytes has a mask of 32 bits, and one of 16 bytes a mask of 16.
# So the first can be negative as a signed number: @signed_mask extends its
# sign, and @lower_half drops its upper bits. Neither may be taken for a number
# that fits 16 bits already. Masks of floating-point lanes have one bit each.
# The exit status is 0 when all of them are right.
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

global @ones : obj<32x32> = {
  i64 -1
  i64 -1
  i64 -1
  i64 -1
}

function @signed_mask(%p : ptr) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    %v = load v256 %p
    %mask = vector v256 pmovmskb %v
    %wide = convert sext i64 i32 %mask
    return i64 %wide
}
function @lower_half(%p : ptr) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    %v = load v256 %p
    %mask = vector v256 pmovmskb %v
    %part = convert trunc u16 i32 %mask
    %low = convert zext i64 u16 %part
    return i64 %low
}
function @float_lanes(%p : ptr) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    %v = load v256 %p
    %mask = vector v256 movmskps %v
    %part = convert trunc i8 i32 %mask
    %low = convert sext i64 i8 %part
    return i64 %low
}
function @wrong() -> i64 [no_inline=yes] {
  block ^entry:
    %a = call i64 @signed_mask(@ones)
    %b = call i64 @lower_half(@ones)
    %c = call i64 @float_lanes(@ones)
    %x = binary xor i64 %a, -1
    %y = binary xor i64 %b, 65535
    %z = binary xor i64 %c, -1
    %xy = binary or i64 %x, %y
    %all = binary or i64 %xy, %z
    return i64 %all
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

function @main() -> i32 {
  block ^entry:
    %ready = call i1 @has_avx2()
    branch %ready, ^run, ^good
  block ^run:
    %wrong = call i64 @wrong()
    %same = cmp eq i64 %wrong, 0
    branch %same, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
