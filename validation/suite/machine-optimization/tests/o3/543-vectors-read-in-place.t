# In a function with AVX an operation reads one vector from memory, at any
# address. @matches needs no register for the two rows that it compares: the
# comparison commutes, so either side can be the one in memory. @looked_up reads
# the indices of a shuffle there and @counted the count of a shift, but
# @table_kept has to load the table. @first_lane adds the lowest lanes only.
# @many_rows has more addresses than registers, so both rows of a comparison
# are found through the frame. @plain has no AVX, where such an operand would have to be aligned. Most
# addresses here are odd. The exit status is 0 when all results are right.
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


global @bytes : obj<160x32> = {
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
  i8 9
  i8 0
  i8 7
  i8 14
  i8 5
  i8 12
  i8 3
  i8 10
  i8 1
  i8 8
  i8 15
  i8 6
  i8 13
  i8 4
  i8 11
  i8 2
}
global @count : obj<32x32> = {
  i64 3
  zero 24
}
global @want_plain : obj<16x16> = {
  i64 149751387928661504
  i64 1298186816642096656
}
global @want_look : obj<32x32> = {
  i64 506097522914230528
  i64 1084818905618843912
  i64 506097522914230528
  i64 1084818905618843912
}
global @want_keep : obj<32x32> = {
  i64 506097522914230528
  i64 1084818905618843912
  i64 506097522914230528
  i64 1084818905618843912
}
global @want_shift : obj<32x32> = {
  i64 599005551714646016
  i64 5192747266568386624
  i64 599005551714646016
  i64 5192747266568386624
}
global @want_less : obj<32x32> = {
  i64 0
  i64 0
  i64 0
  i64 0
}
global @table : obj<4352x32> = {
  i64 72622751638225152
  i64 216735740657271552
  i64 72622751638225152
  i64 216735740657271552
  i64 72622751638225152
  i64 216735740657271552
  i64 72622751638225152
  i64 216735740657271552
  i64 72622751638225152
  i64 216735740657271552
  i64 72622751638225152
  i64 216735740657271552
  i64 72622751638225152
  i64 216735740657271552
  i64 72622751638225152
  i64 216735740657271552
  zero 3968
  i64 1
  i64 6
  i64 11
  i64 16
  i64 21
  i64 26
  i64 31
  i64 36
  i64 41
  i64 46
  i64 51
  i64 56
  i64 61
  i64 2
  i64 7
  i64 12
  i64 17
  i64 22
  zero 112
}
global @floats : obj<32x16> = {
  f32 1.5
  f32 8.0
  f32 8.0
  f32 8.0
  f32 2.25
  f32 9.0
  f32 9.0
  f32 9.0
}
global @text : obj<128x32> = {
  zero 20
  i8 9
  i8 9
  zero 18
  i8 10
  zero 29
  i8 9
  i8 10
  zero 56
}
global @nines : obj<32x32> = {
  i64 651061555542690057
  i64 651061555542690057
  i64 651061555542690057
  i64 651061555542690057
}
global @tens : obj<32x32> = {
  i64 723401728380766730
  i64 723401728380766730
  i64 723401728380766730
  i64 723401728380766730
}

function @matches(%p : ptr, %n : i64) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    %a = load v256 @nines
    %b = load v256 @tens
    jump ^row
  block ^row:
    %i = phi i64 [^entry: 0, ^next: %up]
    %at = index i8 %p, %i
    %next = index i8 %at, 1
    %v = load v256 %at
    %w = load v256 %next
    %x = vector v256 pcmpeqb %v, %a
    %y = vector v256 pcmpeqb %b, %w
    %both = vector v256 pand %x, %y
    %mask = vector v256 pmovmskb %both
    %none = cmp eq i32 %mask, 0
    branch %none, ^next, ^found
  block ^next:
    %up = binary add i64 %i, 32
    %more = cmp ult i64 %up, %n
    branch %more, ^row, ^missing
  block ^found:
    %bit = unary ctz i32 %mask
    %low = convert sext i64 i32 %bit
    %place = binary add i64 %i, %low
    return i64 %place
  block ^missing:
    return i64 -1
}
function @looked_up(%p : ptr, %q : ptr, %o : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %a = load v256 %p
    %b = load v256 %q
    %r = vector v256 pshufb %a, %b
    store v256 %r, %o
    return void
}
function @table_kept(%p : ptr, %q : ptr, %o : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %a = load v256 %p
    %b = load v256 %q
    %r = vector v256 pshufb %b, %a
    store v256 %r, %o
    return void
}
function @difference(%p : ptr, %q : ptr, %o : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %a = load v256 %p
    %b = load v256 %q
    %r = vector v256 psubb %b, %a
    store v256 %r, %o
    return void
}
function @counted(%p : ptr, %q : ptr, %o : ptr) -> void [no_inline=yes, avx2=yes] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r = vector psllw %a, %b
    store v128 %r, %o
    return void
}
function @first_lane(%p : ptr, %q : ptr) -> f32 [no_inline=yes, avx2=yes] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r = vector addss %a, %b
    %low = vector tof32 %r
    return f32 %low
}
function @plain(%p : ptr, %q : ptr, %o : ptr) -> void [no_inline=yes] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r = vector paddb %a, %b
    store v128 %r, %o
    return void
}
function @many_rows(%p : ptr) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    %s0 = index i8 %p, 4096
    %o0 = load i64 %s0
    %p0 = index i8 %p, %o0
    %s1 = index i8 %p, 4104
    %o1 = load i64 %s1
    %p1 = index i8 %p, %o1
    %s2 = index i8 %p, 4112
    %o2 = load i64 %s2
    %p2 = index i8 %p, %o2
    %s3 = index i8 %p, 4120
    %o3 = load i64 %s3
    %p3 = index i8 %p, %o3
    %s4 = index i8 %p, 4128
    %o4 = load i64 %s4
    %p4 = index i8 %p, %o4
    %s5 = index i8 %p, 4136
    %o5 = load i64 %s5
    %p5 = index i8 %p, %o5
    %s6 = index i8 %p, 4144
    %o6 = load i64 %s6
    %p6 = index i8 %p, %o6
    %s7 = index i8 %p, 4152
    %o7 = load i64 %s7
    %p7 = index i8 %p, %o7
    %s8 = index i8 %p, 4160
    %o8 = load i64 %s8
    %p8 = index i8 %p, %o8
    %s9 = index i8 %p, 4168
    %o9 = load i64 %s9
    %p9 = index i8 %p, %o9
    %s10 = index i8 %p, 4176
    %o10 = load i64 %s10
    %p10 = index i8 %p, %o10
    %s11 = index i8 %p, 4184
    %o11 = load i64 %s11
    %p11 = index i8 %p, %o11
    %s12 = index i8 %p, 4192
    %o12 = load i64 %s12
    %p12 = index i8 %p, %o12
    %s13 = index i8 %p, 4200
    %o13 = load i64 %s13
    %p13 = index i8 %p, %o13
    %s14 = index i8 %p, 4208
    %o14 = load i64 %s14
    %p14 = index i8 %p, %o14
    %s15 = index i8 %p, 4216
    %o15 = load i64 %s15
    %p15 = index i8 %p, %o15
    %s16 = index i8 %p, 4224
    %o16 = load i64 %s16
    %p16 = index i8 %p, %o16
    %s17 = index i8 %p, 4232
    %o17 = load i64 %s17
    %p17 = index i8 %p, %o17
    call void @touch(%p)
    %a0 = load v256 %p0
    %b0 = load v256 %p1
    %c0 = vector v256 pcmpeqb %a0, %b0
    %m0 = vector v256 pmovmskb %c0
    %w0 = convert sext i64 i32 %m0
    %a2 = load v256 %p2
    %b2 = load v256 %p3
    %c2 = vector v256 pcmpeqb %a2, %b2
    %m2 = vector v256 pmovmskb %c2
    %w2 = convert sext i64 i32 %m2
    %a4 = load v256 %p4
    %b4 = load v256 %p5
    %c4 = vector v256 pcmpeqb %a4, %b4
    %m4 = vector v256 pmovmskb %c4
    %w4 = convert sext i64 i32 %m4
    %a6 = load v256 %p6
    %b6 = load v256 %p7
    %c6 = vector v256 pcmpeqb %a6, %b6
    %m6 = vector v256 pmovmskb %c6
    %w6 = convert sext i64 i32 %m6
    %a8 = load v256 %p8
    %b8 = load v256 %p9
    %c8 = vector v256 pcmpeqb %a8, %b8
    %m8 = vector v256 pmovmskb %c8
    %w8 = convert sext i64 i32 %m8
    %a10 = load v256 %p10
    %b10 = load v256 %p11
    %c10 = vector v256 pcmpeqb %a10, %b10
    %m10 = vector v256 pmovmskb %c10
    %w10 = convert sext i64 i32 %m10
    %a12 = load v256 %p12
    %b12 = load v256 %p13
    %c12 = vector v256 pcmpeqb %a12, %b12
    %m12 = vector v256 pmovmskb %c12
    %w12 = convert sext i64 i32 %m12
    %a14 = load v256 %p14
    %b14 = load v256 %p15
    %c14 = vector v256 pcmpeqb %a14, %b14
    %m14 = vector v256 pmovmskb %c14
    %w14 = convert sext i64 i32 %m14
    %a16 = load v256 %p16
    %b16 = load v256 %p17
    %c16 = vector v256 pcmpeqb %a16, %b16
    %m16 = vector v256 pmovmskb %c16
    %w16 = convert sext i64 i32 %m16
    %t0 = binary xor i64 %w0, 0
    %x2 = binary mul i64 %t0, 31
    %t2 = binary add i64 %x2, %w2
    %x4 = binary mul i64 %t2, 31
    %t4 = binary add i64 %x4, %w4
    %x6 = binary mul i64 %t4, 31
    %t6 = binary add i64 %x6, %w6
    %x8 = binary mul i64 %t6, 31
    %t8 = binary add i64 %x8, %w8
    %x10 = binary mul i64 %t8, 31
    %t10 = binary add i64 %x10, %w10
    %x12 = binary mul i64 %t10, 31
    %t12 = binary add i64 %x12, %w12
    %x14 = binary mul i64 %t12, 31
    %t14 = binary add i64 %x14, %w14
    %x16 = binary mul i64 %t14, 31
    %t16 = binary add i64 %x16, %w16
    %y0 = load i8 %p0
    %z0 = convert sext i64 i8 %y0
    %u0 = binary add i64 %t16, %z0
    %y1 = load i8 %p1
    %z1 = convert sext i64 i8 %y1
    %u1 = binary add i64 %u0, %z1
    %y2 = load i8 %p2
    %z2 = convert sext i64 i8 %y2
    %u2 = binary add i64 %u1, %z2
    %y3 = load i8 %p3
    %z3 = convert sext i64 i8 %y3
    %u3 = binary add i64 %u2, %z3
    %y4 = load i8 %p4
    %z4 = convert sext i64 i8 %y4
    %u4 = binary add i64 %u3, %z4
    %y5 = load i8 %p5
    %z5 = convert sext i64 i8 %y5
    %u5 = binary add i64 %u4, %z5
    %y6 = load i8 %p6
    %z6 = convert sext i64 i8 %y6
    %u6 = binary add i64 %u5, %z6
    %y7 = load i8 %p7
    %z7 = convert sext i64 i8 %y7
    %u7 = binary add i64 %u6, %z7
    %y8 = load i8 %p8
    %z8 = convert sext i64 i8 %y8
    %u8 = binary add i64 %u7, %z8
    %y9 = load i8 %p9
    %z9 = convert sext i64 i8 %y9
    %u9 = binary add i64 %u8, %z9
    %y10 = load i8 %p10
    %z10 = convert sext i64 i8 %y10
    %u10 = binary add i64 %u9, %z10
    %y11 = load i8 %p11
    %z11 = convert sext i64 i8 %y11
    %u11 = binary add i64 %u10, %z11
    %y12 = load i8 %p12
    %z12 = convert sext i64 i8 %y12
    %u12 = binary add i64 %u11, %z12
    %y13 = load i8 %p13
    %z13 = convert sext i64 i8 %y13
    %u13 = binary add i64 %u12, %z13
    %y14 = load i8 %p14
    %z14 = convert sext i64 i8 %y14
    %u14 = binary add i64 %u13, %z14
    %y15 = load i8 %p15
    %z15 = convert sext i64 i8 %y15
    %u15 = binary add i64 %u14, %z15
    %y16 = load i8 %p16
    %z16 = convert sext i64 i8 %y16
    %u16 = binary add i64 %u15, %z16
    %y17 = load i8 %p17
    %z17 = convert sext i64 i8 %y17
    %u17 = binary add i64 %u16, %z17
    return i64 %u17
}
function @touch(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %at = index i8 %p, 4300
    store i64 1, %at
    return void
}
function @differ(%a : ptr, %b : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^word
  block ^word:
    %i = phi i64 [^entry: 0, ^word: %up]
    %any = phi i64 [^entry: 0, ^word: %all]
    %pa = index i8 %a, %i
    %pb = index i8 %b, %i
    %x = load i64 %pa
    %y = load i64 %pb
    %d = binary xor i64 %x, %y
    %all = binary or i64 %any, %d
    %up = binary add i64 %i, 8
    %more = cmp ult i64 %up, %n
    branch %more, ^word, ^done
  block ^done:
    return i64 %all
}
function @wrong() -> i64 [no_inline=yes] {
  slot $o : obj<33x1>
  slot $f : obj<9x1>
  block ^entry:
    %p = index i8 @bytes, 17
    %q = index i8 @bytes, 65
    %start = addr $o
    %o = index i8 %start, 1
    call void @looked_up(%p, %q, %o)
    %1 = call i64 @differ(%o, @want_look, 32)
    call void @table_kept(%p, %q, %o)
    %2 = call i64 @differ(%o, @want_keep, 32)
    call void @difference(%p, %q, %o)
    %3 = call i64 @differ(%o, @want_less, 32)
    call void @counted(%p, @count, %o)
    %4 = call i64 @differ(%o, @want_shift, 16)
    call void @plain(%p, %q, %o)
    %5 = call i64 @differ(%o, @want_plain, 16)
    %text = index i8 @text, 1
    %place = call i64 @matches(%text, 96)
    %6 = binary xor i64 %place, 69
    %other = index i8 @floats, 16
    %float = call f32 @first_lane(@floats, %other)
    %off = cmp ne f32 %float, 3.75
    %7 = convert zext i64 i1 %off
    %12 = binary or i64 %1, %2
    %34 = binary or i64 %3, %4
    %56 = binary or i64 %5, %6
    %14 = binary or i64 %12, %34
    %16 = binary or i64 %14, %56
    %17 = binary or i64 %16, %7
    %rows = call i64 @many_rows(@table)
    %8 = binary xor i64 %rows, 4843361249202297611
    %18 = binary or i64 %17, %8
    return i64 %18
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
