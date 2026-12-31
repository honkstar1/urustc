# A vector is stored, and an `or` of its four words is compared with zero. That
# is one test of the whole vector where the function may use AVX2. In @first the
# common bits are read after a hit only. The others need the words: @three_words
# leaves one out, @changed writes to one, @kept returns one, and @halves may not
# use AVX2.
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

global @text : obj<96x32> [binding=internal] = {
  zero 32
  i64 0
  i64 0
  i64 256
  i64 0
  i64 0
  i64 0
  i64 0
  i64 1
}

global @sevens : obj<32x32> [binding=internal] = {
  i64 1799
  i64 1799
  i64 1799
  i64 1799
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

function @nothing(%p : ptr, %q : ptr) -> i64 [no_inline=yes, avx2=yes] {
  slot $bits : obj<32x32>
  block ^entry:
    %p1 = index i8 %p, 16
    %q1 = index i8 %q, 16
    %pl = load v128 %p
    %ph = load v128 %p1
    %ql = load v128 %q
    %qh = load v128 %q1
    %low = vector pand %pl, %ql
    %high = vector pand %ph, %qh
    %b = addr $bits
    %b1 = index i8 %b, 16
    store v128 %low, %b
    store v128 %high, %b1
    %w = addr $bits
    %w0 = load i64 %w
    %a1 = index i8 %w, 8
    %w1 = load i64 %a1
    %o1 = binary or i64 %w0, %w1
    %a2 = index i8 %w, 16
    %w2 = load i64 %a2
    %o2 = binary or i64 %o1, %w2
    %a3 = index i8 %w, 24
    %w3 = load i64 %a3
    %o3 = binary or i64 %o2, %w3
    %none = cmp eq i64 %o3, 0
    %n = convert zext i64 i1 %none
    return i64 %n
}

function @first(%p0 : ptr, %q : ptr, %end : ptr) -> i64 [no_inline=yes, avx2=yes] {
  slot $bits : obj<32x32>
  block ^entry:
    jump ^loop
  block ^loop:
    %p = phi ptr [^entry: %p0, ^next: %after]
    %p1 = index i8 %p, 16
    %q1 = index i8 %q, 16
    %pl = load v128 %p
    %ph = load v128 %p1
    %ql = load v128 %q
    %qh = load v128 %q1
    %low = vector pand %pl, %ql
    %high = vector pand %ph, %qh
    %b = addr $bits
    %b1 = index i8 %b, 16
    store v128 %low, %b
    store v128 %high, %b1
    %w = addr $bits
    %w0 = load i64 %w
    %a1 = index i8 %w, 8
    %w1 = load i64 %a1
    %o1 = binary or i64 %w0, %w1
    %a2 = index i8 %w, 16
    %w2 = load i64 %a2
    %o2 = binary or i64 %o1, %w2
    %a3 = index i8 %w, 24
    %w3 = load i64 %a3
    %o3 = binary or i64 %o2, %w3
    branch %o3, ^hit, ^next
  block ^next:
    %after = index i8 %p, 32
    %more = cmp ult ptr %after, %end
    branch %more, ^loop, ^nothing
  block ^hit:
    %zl = vector pcmpeqb %low, 0
    %zh = vector pcmpeqb %high, 0
    %ml = vector pmovmskb %zl
    %mh = vector pmovmskb %zh
    %l = convert zext i64 i32 %ml
    %h = convert zext i64 i32 %mh
    %h16 = binary shl i64 %h, 16
    %m = binary or i64 %l, %h16
    return i64 %m
  block ^nothing:
    return i64 0
}

function @three_words(%p : ptr, %q : ptr) -> i64 [no_inline=yes, avx2=yes] {
  slot $bits : obj<32x32>
  block ^entry:
    %p1 = index i8 %p, 16
    %q1 = index i8 %q, 16
    %pl = load v128 %p
    %ph = load v128 %p1
    %ql = load v128 %q
    %qh = load v128 %q1
    %low = vector pand %pl, %ql
    %high = vector pand %ph, %qh
    %b = addr $bits
    %b1 = index i8 %b, 16
    store v128 %low, %b
    store v128 %high, %b1
    %w = addr $bits
    %w0 = load i64 %w
    %a1 = index i8 %w, 8
    %w1 = load i64 %a1
    %o1 = binary or i64 %w0, %w1
    %a3 = index i8 %w, 24
    %w3 = load i64 %a3
    %o3 = binary or i64 %o1, %w3
    %none = cmp eq i64 %o3, 0
    %n = convert zext i64 i1 %none
    return i64 %n
}

function @changed(%p : ptr, %q : ptr) -> i64 [no_inline=yes, avx2=yes] {
  slot $bits : obj<32x32>
  block ^entry:
    %p1 = index i8 %p, 16
    %q1 = index i8 %q, 16
    %pl = load v128 %p
    %ph = load v128 %p1
    %ql = load v128 %q
    %qh = load v128 %q1
    %low = vector pand %pl, %ql
    %high = vector pand %ph, %qh
    %b = addr $bits
    %b1 = index i8 %b, 16
    store v128 %low, %b
    store v128 %high, %b1
    %b2 = index i8 %b, 8
    %other = load i64 %q
    store i64 %other, %b2
    %w = addr $bits
    %w0 = load i64 %w
    %a1 = index i8 %w, 8
    %w1 = load i64 %a1
    %o1 = binary or i64 %w0, %w1
    %a2 = index i8 %w, 16
    %w2 = load i64 %a2
    %o2 = binary or i64 %o1, %w2
    %a3 = index i8 %w, 24
    %w3 = load i64 %a3
    %o3 = binary or i64 %o2, %w3
    %none = cmp eq i64 %o3, 0
    %n = convert zext i64 i1 %none
    return i64 %n
}

function @kept(%p : ptr, %q : ptr) -> i64 [no_inline=yes, avx2=yes] {
  slot $bits : obj<32x32>
  block ^entry:
    %p1 = index i8 %p, 16
    %q1 = index i8 %q, 16
    %pl = load v128 %p
    %ph = load v128 %p1
    %ql = load v128 %q
    %qh = load v128 %q1
    %low = vector pand %pl, %ql
    %high = vector pand %ph, %qh
    %b = addr $bits
    %b1 = index i8 %b, 16
    store v128 %low, %b
    store v128 %high, %b1
    %w = addr $bits
    %w0 = load i64 %w
    %a1 = index i8 %w, 8
    %w1 = load i64 %a1
    %o1 = binary or i64 %w0, %w1
    %a2 = index i8 %w, 16
    %w2 = load i64 %a2
    %o2 = binary or i64 %o1, %w2
    %a3 = index i8 %w, 24
    %w3 = load i64 %a3
    %o3 = binary or i64 %o2, %w3
    %none = cmp eq i64 %o3, 0
    %n = convert zext i64 i1 %none
    %u = binary add i64 %n, %w3
    return i64 %u
}

function @halves(%p : ptr, %q : ptr) -> i64 [no_inline=yes] {
  slot $bits : obj<32x32>
  block ^entry:
    %p1 = index i8 %p, 16
    %q1 = index i8 %q, 16
    %pl = load v128 %p
    %ph = load v128 %p1
    %ql = load v128 %q
    %qh = load v128 %q1
    %low = vector pand %pl, %ql
    %high = vector pand %ph, %qh
    %b = addr $bits
    %b1 = index i8 %b, 16
    store v128 %low, %b
    store v128 %high, %b1
    %w = addr $bits
    %w0 = load i64 %w
    %a1 = index i8 %w, 8
    %w1 = load i64 %a1
    %o1 = binary or i64 %w0, %w1
    %a2 = index i8 %w, 16
    %w2 = load i64 %a2
    %o2 = binary or i64 %o1, %w2
    %a3 = index i8 %w, 24
    %w3 = load i64 %a3
    %o3 = binary or i64 %o2, %w3
    %none = cmp eq i64 %o3, 0
    %n = convert zext i64 i1 %none
    return i64 %n
}

function @main() -> i32 {
  block ^entry:
    %second = index i8 @text, 32
    %third = index i8 @text, 64
    %end = index i8 @text, 96
    %h0 = call i64 @halves(@text, @sevens)
    %h1 = call i64 @halves(%second, @sevens)
    %h2 = binary shl i64 %h1, 1
    %h = binary or i64 %h0, %h2
    %h_ok = cmp eq i64 %h, 1
    branch %h_ok, ^ask, ^bad
  block ^ask:
    %ready = call i1 @has_avx2()
    branch %ready, ^wide, ^good
  block ^wide:
    %n0 = call i64 @nothing(@text, @sevens)
    %n1 = call i64 @nothing(%second, @sevens)
    %n2 = call i64 @nothing(%third, @sevens)
    %n10 = binary mul i64 %n1, 10
    %n20 = binary mul i64 %n2, 100
    %f0 = call i64 @first(@text, @sevens, %end)
    %f1 = call i64 @first(%third, @sevens, %end)
    %f2 = call i64 @first(@text, @sevens, %second)
    %t1 = call i64 @three_words(%second, @sevens)
    %t2 = call i64 @three_words(%third, @sevens)
    %c = call i64 @changed(@text, @sevens)
    %k0 = call i64 @kept(@text, @sevens)
    %k1 = call i64 @kept(%third, @sevens)
    %n_a = binary add i64 %n0, %n10
    %n_b = binary add i64 %n_a, %n20
    %n_ok = cmp eq i64 %n_b, 1
    %f0_ok = cmp eq i64 %f0, 4294836223
    %f1_ok = cmp eq i64 %f1, 4278190079
    %f2_ok = cmp eq i64 %f2, 0
    %t1_ok = cmp eq i64 %t1, 1
    %t2_ok = cmp eq i64 %t2, 0
    %c_ok = cmp eq i64 %c, 0
    %k0_ok = cmp eq i64 %k0, 1
    %k1_ok = cmp eq i64 %k1, 1
    %r0 = select i1 %n_ok, %f0_ok, 0
    %r1 = select i1 %f1_ok, %r0, 0
    %r2 = select i1 %f2_ok, %r1, 0
    %r3 = select i1 %t1_ok, %r2, 0
    %r4 = select i1 %t2_ok, %r3, 0
    %r5 = select i1 %c_ok, %r4, 0
    %r6 = select i1 %k0_ok, %r5, 0
    %r7 = select i1 %k1_ok, %r6, 0
    branch %r7, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
