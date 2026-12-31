# A test of a vector sets the flags. @first_set branches on them, so no register
# needs its answer. @remembered returns the answer as well as branching on it,
# and @both_ways reads it in two branches. There it has to be a number.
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


global @rows : obj<128x32> = {
  zero 72
  i64 256
  zero 48
}

function @first_set(%p : ptr, %n : i64) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    jump ^row
  block ^row:
    %i = phi i64 [^entry: 0, ^next: %up]
    %at = index i8 %p, %i
    %v = load v256 %at
    %none = vector v256 ptestz %v, %v
    %empty = cmp ne i32 %none, 0
    branch %empty, ^next, ^found
  block ^next:
    %up = binary add i64 %i, 32
    %more = cmp ult i64 %up, %n
    branch %more, ^row, ^missing
  block ^found:
    return i64 %i
  block ^missing:
    return i64 -1
}
function @remembered(%p : ptr, %o : ptr) -> i32 [no_inline=yes, avx2=yes] {
  block ^entry:
    %v = load v256 %p
    %none = vector v256 ptestz %v, %v
    %empty = cmp ne i32 %none, 0
    branch %empty, ^skip, ^mark
  block ^mark:
    store i64 7, %o
    return i32 %none
  block ^skip:
    return i32 %none
}
function @both_ways(%p : ptr, %q : ptr, %o : ptr) -> i64 [no_inline=yes, avx2=yes] {
  block ^entry:
    %v = load v256 %p
    %none = vector v256 ptestz %v, %v
    %empty = cmp ne i32 %none, 0
    branch %empty, ^low, ^high
  block ^low:
    store i64 1, %o
    jump ^again
  block ^high:
    store i64 2, %o
    jump ^again
  block ^again:
    %w = load v256 %q
    %others = vector v256 ptestz %w, %w
    %sum = binary add i32 %none, %others
    %two = cmp eq i32 %sum, 2
    branch %two, ^all, ^some
  block ^all:
    return i64 100
  block ^some:
    return i64 200
}
function @wrong() -> i64 [no_inline=yes] {
  slot $o : i64
  block ^entry:
    %row = call i64 @first_set(@rows, 128)
    %x = binary xor i64 %row, 64
    %short = call i64 @first_set(@rows, 64)
    %y = binary xor i64 %short, -1
    %o = addr $o
    %full = index i8 @rows, 64
    store i64 0, $o
    %a = call i32 @remembered(@rows, %o)
    %kept = load i64 $o
    %b = call i32 @remembered(%full, %o)
    %marked = load i64 $o
    %seven = binary xor i64 %marked, 7
    %one = binary xor i32 %a, 1
    %answers = binary or i32 %one, %b
    %z = convert sext i64 i32 %answers
    %c = call i64 @both_ways(@rows, @rows, %o)
    %first = load i64 $o
    %d = call i64 @both_ways(%full, @rows, %o)
    %second = load i64 $o
    %cc = binary xor i64 %c, 100
    %dd = binary xor i64 %d, 200
    %ff = binary xor i64 %first, 1
    %ss = binary xor i64 %second, 2
    %1 = binary or i64 %x, %y
    %2 = binary or i64 %1, %kept
    %3 = binary or i64 %2, %seven
    %4 = binary or i64 %3, %z
    %5 = binary or i64 %4, %cc
    %6 = binary or i64 %5, %dd
    %7 = binary or i64 %6, %ff
    %8 = binary or i64 %7, %ss
    return i64 %8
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
