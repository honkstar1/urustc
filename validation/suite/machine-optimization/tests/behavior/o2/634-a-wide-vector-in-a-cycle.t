# At the join, `%all` moves from YMM2 to XMM0 and `%half` from XMM0 to XMM2: the
# block @mixed writes XMM0 and XMM1, `%all` is live over the first one and `%half`
# over the second. The two moves are a cycle, so one of the values waits in a
# third register. That is the wide one, whole, though what takes its place has 16
# bytes. @mixed is VPTEST with the answer that there are common bits and others.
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

assembly @mixed intel none 1 24 7 3 {
  operand i32 -1 0 2 0 0 {
    alternative 1 1 -1 {
      group (rax:0)
    }
  }
  operand obj<32x32> 1 -1 1 1 0 {
    alternative 1 0 -1 {
      group (xmm0:0)
    }
  }
  operand obj<32x32> 2 -1 1 1 0 {
    alternative 1 0 -1 {
      group (xmm1:0)
    }
  }
  text ".byte 0x31, 0xc0, 0xc4, 0xe2, 0x7d, 0x17, 0xc1, 0x0f, 0x97, 0xc0"
}

global @numbers : obj<64x32> [binding=internal] = {
  i64 0
  i64 0
  i64 1
  i64 1
  i64 0
  i64 0
  i64 3
  i64 3
}

function @swapped(%p : ptr, %out : ptr, %left : i64) -> i32 [no_inline=yes, avx2=yes] {
  slot $a : obj<32x32>
  slot $b : obj<32x32>
  slot $r : i32
  block ^entry:
    %pa = addr $a
    %pb = addr $b
    %pr = addr $r
    %q = index i8 %p, 32
    %wide = load v256 %q
    store v256 %wide, %pa
    store v256 %wide, %pb
    asm @mixed(%pr, %pa, %pb)
    %same = load i32 $r
    %q1 = index i8 %p, 16
    %short = load v128 %q1
    branch %left, ^left, ^right
  block ^left:
    %all1 = vector v256 paddq %wide, %wide
    %half1 = vector paddq %short, %short
    jump ^join
  block ^right:
    %all2 = vector v256 paddd %wide, %wide
    %half2 = vector paddd %short, %short
    jump ^join
  block ^join:
    %half = phi v128 [^left: %half1, ^right: %half2]
    %all = phi v256 [^left: %all1, ^right: %all2]
    store v256 %all, %pa
    asm @mixed(%pr, %pa, %pb)
    store v128 %half, %out
    %some = load i32 $r
    %x = binary add i32 %same, %some
    return i32 %x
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

function @main() -> i32 [role=entry] {
  slot $out : obj<16x16>
  block ^entry:
    %ready = call i1 @has_avx2()
    branch %ready, ^one, ^good
  block ^one:
    %out = addr $out
    %l = call i32 @swapped(@numbers, %out, 1)
    %r = call i32 @swapped(@numbers, %out, 0)
    %sum = binary add i32 %l, %r
    %ok = cmp eq i32 %sum, 2
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
