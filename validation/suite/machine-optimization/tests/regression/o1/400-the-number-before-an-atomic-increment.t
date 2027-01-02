# An atomic operation returns the number that one was added to, as a sum less
# one. Where only the branch ending the block asks for the sign of that number,
# the flags of a `lock_add` answer: it is negative exactly if the sum, had it
# room, is not above zero. That is `le`, which looks at the overflow as well,
# so `@share` and `@fresh` need no result register. The greatest number becomes
# the least one, and was still no negative number. `@sum` asks for the sign of
# the sum itself, `@pair` adds two, and `@kept` returns the number.
function @share(%count : ptr) -> i32 [binding=strong, no_inline=yes] {
  block ^entry:
    %sum = atomic_add_fetch i64 %count, 1, 0
    %before = binary sub i64 %sum, 1
    %many = cmp lt i64 %before, 0
    branch %many, ^over, ^fine
  block ^over:
    return i32 1
  block ^fine:
    return i32 0
}

function @fresh(%count : ptr) -> i32 [binding=strong, no_inline=yes] {
  block ^entry:
    %sum = atomic_add_fetch i32 %count, 1, 5
    %before = binary sub i32 %sum, 1
    %few = cmp ge i32 %before, 0
    branch %few, ^fine, ^over
  block ^fine:
    return i32 0
  block ^over:
    return i32 1
}

function @sum(%count : ptr) -> i32 [binding=strong, no_inline=yes] {
  block ^entry:
    %sum = atomic_add_fetch i64 %count, 1, 0
    %many = cmp lt i64 %sum, 0
    branch %many, ^over, ^fine
  block ^over:
    return i32 1
  block ^fine:
    return i32 0
}

function @pair(%count : ptr) -> i32 [binding=strong, no_inline=yes] {
  block ^entry:
    %sum = atomic_add_fetch i64 %count, 2, 0
    %before = binary sub i64 %sum, 2
    %many = cmp lt i64 %before, 0
    branch %many, ^over, ^fine
  block ^over:
    return i32 1
  block ^fine:
    return i32 0
}

function @kept(%count : ptr) -> i64 [binding=strong, no_inline=yes] {
  block ^entry:
    %sum = atomic_add_fetch i64 %count, 1, 0
    %before = binary sub i64 %sum, 1
    %many = cmp lt i64 %before, 0
    branch %many, ^over, ^fine
  block ^over:
    return i64 7
  block ^fine:
    return i64 %before
}

function @main() -> i32 [role=entry] {
  slot $w : i64
  slot $h : i32
  block ^entry:
    %w = addr $w
    %h = addr $h
    store i64 -1, %w
    %r0 = call i32 @share(%w)
    %o0 = cmp eq i32 %r0, 1
    store i64 0, %w
    %r1 = call i32 @share(%w)
    %o1 = cmp eq i32 %r1, 0
    store i64 9223372036854775807, %w
    %r2 = call i32 @share(%w)
    %o2 = cmp eq i32 %r2, 0
    store i64 -9223372036854775808, %w
    %r3 = call i32 @share(%w)
    %o3 = cmp eq i32 %r3, 1
    store i64 -2, %w
    %r4 = call i32 @share(%w)
    %o4 = cmp eq i32 %r4, 1
    store i64 5, %w
    %r5 = call i32 @share(%w)
    %o5 = cmp eq i32 %r5, 0
    store i32 -1, %h
    %r6 = call i32 @fresh(%h)
    %o6 = cmp eq i32 %r6, 1
    store i32 0, %h
    %r7 = call i32 @fresh(%h)
    %o7 = cmp eq i32 %r7, 0
    store i32 2147483647, %h
    %r8 = call i32 @fresh(%h)
    %o8 = cmp eq i32 %r8, 0
    store i32 -2147483648, %h
    %r9 = call i32 @fresh(%h)
    %o9 = cmp eq i32 %r9, 1
    store i64 -1, %w
    %r10 = call i32 @sum(%w)
    %o10 = cmp eq i32 %r10, 0
    store i64 0, %w
    %r11 = call i32 @sum(%w)
    %o11 = cmp eq i32 %r11, 0
    store i64 9223372036854775807, %w
    %r12 = call i32 @sum(%w)
    %o12 = cmp eq i32 %r12, 1
    store i64 -2, %w
    %r13 = call i32 @sum(%w)
    %o13 = cmp eq i32 %r13, 1
    store i64 -1, %w
    %r14 = call i32 @pair(%w)
    %o14 = cmp eq i32 %r14, 1
    store i64 -2, %w
    %r15 = call i32 @pair(%w)
    %o15 = cmp eq i32 %r15, 1
    store i64 0, %w
    %r16 = call i32 @pair(%w)
    %o16 = cmp eq i32 %r16, 0
    store i64 9223372036854775806, %w
    %r17 = call i32 @pair(%w)
    %o17 = cmp eq i32 %r17, 0
    store i64 9223372036854775807, %w
    %r18 = call i32 @pair(%w)
    %o18 = cmp eq i32 %r18, 0
    store i64 -1, %w
    %r19 = call i64 @kept(%w)
    %o19 = cmp eq i64 %r19, 7
    store i64 41, %w
    %r20 = call i64 @kept(%w)
    %o20 = cmp eq i64 %r20, 41
    store i64 9223372036854775807, %w
    %r21 = call i64 @kept(%w)
    %o21 = cmp eq i64 %r21, 9223372036854775807
    %last = load i64 %w
    %o22 = cmp eq i64 %last, -9223372036854775808
    %a0 = convert trunc i32 i64 %o0
    %t1 = convert trunc i32 i64 %o1
    %a1 = binary and i32 %a0, %t1
    %t2 = convert trunc i32 i64 %o2
    %a2 = binary and i32 %a1, %t2
    %t3 = convert trunc i32 i64 %o3
    %a3 = binary and i32 %a2, %t3
    %t4 = convert trunc i32 i64 %o4
    %a4 = binary and i32 %a3, %t4
    %t5 = convert trunc i32 i64 %o5
    %a5 = binary and i32 %a4, %t5
    %t6 = convert trunc i32 i64 %o6
    %a6 = binary and i32 %a5, %t6
    %t7 = convert trunc i32 i64 %o7
    %a7 = binary and i32 %a6, %t7
    %t8 = convert trunc i32 i64 %o8
    %a8 = binary and i32 %a7, %t8
    %t9 = convert trunc i32 i64 %o9
    %a9 = binary and i32 %a8, %t9
    %t10 = convert trunc i32 i64 %o10
    %a10 = binary and i32 %a9, %t10
    %t11 = convert trunc i32 i64 %o11
    %a11 = binary and i32 %a10, %t11
    %t12 = convert trunc i32 i64 %o12
    %a12 = binary and i32 %a11, %t12
    %t13 = convert trunc i32 i64 %o13
    %a13 = binary and i32 %a12, %t13
    %t14 = convert trunc i32 i64 %o14
    %a14 = binary and i32 %a13, %t14
    %t15 = convert trunc i32 i64 %o15
    %a15 = binary and i32 %a14, %t15
    %t16 = convert trunc i32 i64 %o16
    %a16 = binary and i32 %a15, %t16
    %t17 = convert trunc i32 i64 %o17
    %a17 = binary and i32 %a16, %t17
    %t18 = convert trunc i32 i64 %o18
    %a18 = binary and i32 %a17, %t18
    %t19 = convert trunc i32 i64 %o19
    %a19 = binary and i32 %a18, %t19
    %t20 = convert trunc i32 i64 %o20
    %a20 = binary and i32 %a19, %t20
    %t21 = convert trunc i32 i64 %o21
    %a21 = binary and i32 %a20, %t21
    %t22 = convert trunc i32 i64 %o22
    %a22 = binary and i32 %a21, %t22
    %code = binary sub i32 1, %a22
    return i32 %code
}
