# A counter is stepped in memory, and its old value decides a branch. The flags of
# `old + k` say how `old` compares with `-k`, so the old value needs no register.
function @rare() -> i64 [no_inline=yes] {
  block ^entry:
    return i64 1
}
# The count of a shared owner must not get past the largest signed number.
function @share(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %new = atomic_add_fetch i64 %p, 1, 0
    %old = binary sub i64 %new, 1
    %test = cmp ugt i64 %old, 9223372036854775807
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
# The same for one thread: only the last number of all is too much.
function @share_alone(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    %new = binary add i64 %old, 1
    store i64 %new, %p
    %test = cmp eq i64 %old, -1
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
function @release_alone(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    %new = binary sub i64 %old, 1
    store i64 %new, %p
    %test = cmp eq i64 %old, 1
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
function @not_below(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %new = atomic_add_fetch i64 %p, -3, 0
    %old = binary sub i64 %new, -3
    %test = cmp ge i64 %old, 3
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
function @at_most(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    %new = binary add i64 %old, 4
    store i64 %new, %p
    %test = cmp le i64 %old, -4
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
function @above(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i32 %p
    %new = binary sub i32 %old, 10
    store i32 %new, %p
    %test = cmp gt i32 %old, 9
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
function @half(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i16 %p
    %new = binary add i16 %old, 1
    store i16 %new, %p
    %test = cmp lt i16 %old, 0
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
function @byte(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i8 %p
    %new = binary sub i8 %old, 1
    store i8 %new, %p
    %test = cmp lt i8 %old, 1
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
# No number is below the least one, but the sum with it overflows for half of them.
function @least_step(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i32 %p
    %new = binary add i32 %old, -2147483648
    store i32 %new, %p
    %test = cmp lt i32 %old, -2147483648
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
# The flags tell nothing about 5.
function @other_bound(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    %new = binary add i64 %old, 1
    store i64 %new, %p
    %test = cmp eq i64 %old, 5
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
# An unsigned order takes the carry, and `inc` and `dec` do not set it.
function @unsigned_order(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    %new = binary add i64 %old, -5
    store i64 %new, %p
    %test = cmp ult i64 %old, 5
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
# The new value against zero is another matter: each of these operations sets the zero
# flag for it.
function @last_bit(%p : ptr, %keep : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    %new = binary and i64 %old, %keep
    store i64 %new, %p
    %none = cmp eq i64 %new, 0
    branch %none, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
# The old value is the result as well, so it has to be in a register.
function @old_is_needed(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    %new = binary add i64 %old, 1
    store i64 %new, %p
    %test = cmp eq i64 %old, -1
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 %old
}
# The second counter is stepped between the first one and its test.
function @two_counters(%p : ptr, %q : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    %new = binary add i64 %old, 1
    store i64 %new, %p
    %other = load i64 %q
    %next = binary add i64 %other, 1
    store i64 %next, %q
    %test = cmp eq i64 %old, -1
    branch %test, ^yes, ^no

  block ^yes:
    %one = call i64 @rare()
    return i64 %one

  block ^no:
    return i64 2
}
function @check(%bad : i64, %result : i64, %wanted : i64, %now : i64, %then : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %x = binary xor i64 %result, %wanted
    %y = binary xor i64 %now, %then
    %z = binary or i64 %x, %y
    %all = binary or i64 %bad, %z
    return i64 %all
}
function @main() -> i64 {
  slot $counter : i64
  slot $other : i64
  block ^entry:
    %p = addr $counter
    %q = addr $other
    store i64 -1, %q
    store i64 0, %p
    %r1 = call i64 @share(%p)
    %m1 = load i64 %p
    %b1 = call i64 @check(0, %r1, 2, %m1, 1)
    store i64 1, %p
    %r2 = call i64 @share(%p)
    %m2 = load i64 %p
    %b2 = call i64 @check(%b1, %r2, 2, %m2, 2)
    store i64 2, %p
    %r3 = call i64 @share(%p)
    %m3 = load i64 %p
    %b3 = call i64 @check(%b2, %r3, 2, %m3, 3)
    store i64 3, %p
    %r4 = call i64 @share(%p)
    %m4 = load i64 %p
    %b4 = call i64 @check(%b3, %r4, 2, %m4, 4)
    store i64 4, %p
    %r5 = call i64 @share(%p)
    %m5 = load i64 %p
    %b5 = call i64 @check(%b4, %r5, 2, %m5, 5)
    store i64 5, %p
    %r6 = call i64 @share(%p)
    %m6 = load i64 %p
    %b6 = call i64 @check(%b5, %r6, 2, %m6, 6)
    store i64 6, %p
    %r7 = call i64 @share(%p)
    %m7 = load i64 %p
    %b7 = call i64 @check(%b6, %r7, 2, %m7, 7)
    store i64 9, %p
    %r8 = call i64 @share(%p)
    %m8 = load i64 %p
    %b8 = call i64 @check(%b7, %r8, 2, %m8, 10)
    store i64 10, %p
    %r9 = call i64 @share(%p)
    %m9 = load i64 %p
    %b9 = call i64 @check(%b8, %r9, 2, %m9, 11)
    store i64 11, %p
    %r10 = call i64 @share(%p)
    %m10 = load i64 %p
    %b10 = call i64 @check(%b9, %r10, 2, %m10, 12)
    store i64 9223372036854775806, %p
    %r11 = call i64 @share(%p)
    %m11 = load i64 %p
    %b11 = call i64 @check(%b10, %r11, 2, %m11, 9223372036854775807)
    store i64 9223372036854775807, %p
    %r12 = call i64 @share(%p)
    %m12 = load i64 %p
    %b12 = call i64 @check(%b11, %r12, 2, %m12, -9223372036854775808)
    store i64 -9223372036854775808, %p
    %r13 = call i64 @share(%p)
    %m13 = load i64 %p
    %b13 = call i64 @check(%b12, %r13, 1, %m13, -9223372036854775807)
    store i64 -9223372036854775807, %p
    %r14 = call i64 @share(%p)
    %m14 = load i64 %p
    %b14 = call i64 @check(%b13, %r14, 1, %m14, -9223372036854775806)
    store i64 -5, %p
    %r15 = call i64 @share(%p)
    %m15 = load i64 %p
    %b15 = call i64 @check(%b14, %r15, 1, %m15, -4)
    store i64 -4, %p
    %r16 = call i64 @share(%p)
    %m16 = load i64 %p
    %b16 = call i64 @check(%b15, %r16, 1, %m16, -3)
    store i64 -2, %p
    %r17 = call i64 @share(%p)
    %m17 = load i64 %p
    %b17 = call i64 @check(%b16, %r17, 1, %m17, -1)
    store i64 -1, %p
    %r18 = call i64 @share(%p)
    %m18 = load i64 %p
    %b18 = call i64 @check(%b17, %r18, 1, %m18, 0)
    store i64 0, %p
    %r19 = call i64 @share_alone(%p)
    %m19 = load i64 %p
    %b19 = call i64 @check(%b18, %r19, 2, %m19, 1)
    store i64 1, %p
    %r20 = call i64 @share_alone(%p)
    %m20 = load i64 %p
    %b20 = call i64 @check(%b19, %r20, 2, %m20, 2)
    store i64 2, %p
    %r21 = call i64 @share_alone(%p)
    %m21 = load i64 %p
    %b21 = call i64 @check(%b20, %r21, 2, %m21, 3)
    store i64 3, %p
    %r22 = call i64 @share_alone(%p)
    %m22 = load i64 %p
    %b22 = call i64 @check(%b21, %r22, 2, %m22, 4)
    store i64 4, %p
    %r23 = call i64 @share_alone(%p)
    %m23 = load i64 %p
    %b23 = call i64 @check(%b22, %r23, 2, %m23, 5)
    store i64 5, %p
    %r24 = call i64 @share_alone(%p)
    %m24 = load i64 %p
    %b24 = call i64 @check(%b23, %r24, 2, %m24, 6)
    store i64 6, %p
    %r25 = call i64 @share_alone(%p)
    %m25 = load i64 %p
    %b25 = call i64 @check(%b24, %r25, 2, %m25, 7)
    store i64 9, %p
    %r26 = call i64 @share_alone(%p)
    %m26 = load i64 %p
    %b26 = call i64 @check(%b25, %r26, 2, %m26, 10)
    store i64 10, %p
    %r27 = call i64 @share_alone(%p)
    %m27 = load i64 %p
    %b27 = call i64 @check(%b26, %r27, 2, %m27, 11)
    store i64 11, %p
    %r28 = call i64 @share_alone(%p)
    %m28 = load i64 %p
    %b28 = call i64 @check(%b27, %r28, 2, %m28, 12)
    store i64 9223372036854775806, %p
    %r29 = call i64 @share_alone(%p)
    %m29 = load i64 %p
    %b29 = call i64 @check(%b28, %r29, 2, %m29, 9223372036854775807)
    store i64 9223372036854775807, %p
    %r30 = call i64 @share_alone(%p)
    %m30 = load i64 %p
    %b30 = call i64 @check(%b29, %r30, 2, %m30, -9223372036854775808)
    store i64 -9223372036854775808, %p
    %r31 = call i64 @share_alone(%p)
    %m31 = load i64 %p
    %b31 = call i64 @check(%b30, %r31, 2, %m31, -9223372036854775807)
    store i64 -9223372036854775807, %p
    %r32 = call i64 @share_alone(%p)
    %m32 = load i64 %p
    %b32 = call i64 @check(%b31, %r32, 2, %m32, -9223372036854775806)
    store i64 -5, %p
    %r33 = call i64 @share_alone(%p)
    %m33 = load i64 %p
    %b33 = call i64 @check(%b32, %r33, 2, %m33, -4)
    store i64 -4, %p
    %r34 = call i64 @share_alone(%p)
    %m34 = load i64 %p
    %b34 = call i64 @check(%b33, %r34, 2, %m34, -3)
    store i64 -2, %p
    %r35 = call i64 @share_alone(%p)
    %m35 = load i64 %p
    %b35 = call i64 @check(%b34, %r35, 2, %m35, -1)
    store i64 -1, %p
    %r36 = call i64 @share_alone(%p)
    %m36 = load i64 %p
    %b36 = call i64 @check(%b35, %r36, 1, %m36, 0)
    store i64 0, %p
    %r37 = call i64 @release_alone(%p)
    %m37 = load i64 %p
    %b37 = call i64 @check(%b36, %r37, 2, %m37, -1)
    store i64 1, %p
    %r38 = call i64 @release_alone(%p)
    %m38 = load i64 %p
    %b38 = call i64 @check(%b37, %r38, 1, %m38, 0)
    store i64 2, %p
    %r39 = call i64 @release_alone(%p)
    %m39 = load i64 %p
    %b39 = call i64 @check(%b38, %r39, 2, %m39, 1)
    store i64 3, %p
    %r40 = call i64 @release_alone(%p)
    %m40 = load i64 %p
    %b40 = call i64 @check(%b39, %r40, 2, %m40, 2)
    store i64 4, %p
    %r41 = call i64 @release_alone(%p)
    %m41 = load i64 %p
    %b41 = call i64 @check(%b40, %r41, 2, %m41, 3)
    store i64 5, %p
    %r42 = call i64 @release_alone(%p)
    %m42 = load i64 %p
    %b42 = call i64 @check(%b41, %r42, 2, %m42, 4)
    store i64 6, %p
    %r43 = call i64 @release_alone(%p)
    %m43 = load i64 %p
    %b43 = call i64 @check(%b42, %r43, 2, %m43, 5)
    store i64 9, %p
    %r44 = call i64 @release_alone(%p)
    %m44 = load i64 %p
    %b44 = call i64 @check(%b43, %r44, 2, %m44, 8)
    store i64 10, %p
    %r45 = call i64 @release_alone(%p)
    %m45 = load i64 %p
    %b45 = call i64 @check(%b44, %r45, 2, %m45, 9)
    store i64 11, %p
    %r46 = call i64 @release_alone(%p)
    %m46 = load i64 %p
    %b46 = call i64 @check(%b45, %r46, 2, %m46, 10)
    store i64 9223372036854775806, %p
    %r47 = call i64 @release_alone(%p)
    %m47 = load i64 %p
    %b47 = call i64 @check(%b46, %r47, 2, %m47, 9223372036854775805)
    store i64 9223372036854775807, %p
    %r48 = call i64 @release_alone(%p)
    %m48 = load i64 %p
    %b48 = call i64 @check(%b47, %r48, 2, %m48, 9223372036854775806)
    store i64 -9223372036854775808, %p
    %r49 = call i64 @release_alone(%p)
    %m49 = load i64 %p
    %b49 = call i64 @check(%b48, %r49, 2, %m49, 9223372036854775807)
    store i64 -9223372036854775807, %p
    %r50 = call i64 @release_alone(%p)
    %m50 = load i64 %p
    %b50 = call i64 @check(%b49, %r50, 2, %m50, -9223372036854775808)
    store i64 -5, %p
    %r51 = call i64 @release_alone(%p)
    %m51 = load i64 %p
    %b51 = call i64 @check(%b50, %r51, 2, %m51, -6)
    store i64 -4, %p
    %r52 = call i64 @release_alone(%p)
    %m52 = load i64 %p
    %b52 = call i64 @check(%b51, %r52, 2, %m52, -5)
    store i64 -2, %p
    %r53 = call i64 @release_alone(%p)
    %m53 = load i64 %p
    %b53 = call i64 @check(%b52, %r53, 2, %m53, -3)
    store i64 -1, %p
    %r54 = call i64 @release_alone(%p)
    %m54 = load i64 %p
    %b54 = call i64 @check(%b53, %r54, 2, %m54, -2)
    store i64 0, %p
    %r55 = call i64 @not_below(%p)
    %m55 = load i64 %p
    %b55 = call i64 @check(%b54, %r55, 2, %m55, -3)
    store i64 1, %p
    %r56 = call i64 @not_below(%p)
    %m56 = load i64 %p
    %b56 = call i64 @check(%b55, %r56, 2, %m56, -2)
    store i64 2, %p
    %r57 = call i64 @not_below(%p)
    %m57 = load i64 %p
    %b57 = call i64 @check(%b56, %r57, 2, %m57, -1)
    store i64 3, %p
    %r58 = call i64 @not_below(%p)
    %m58 = load i64 %p
    %b58 = call i64 @check(%b57, %r58, 1, %m58, 0)
    store i64 4, %p
    %r59 = call i64 @not_below(%p)
    %m59 = load i64 %p
    %b59 = call i64 @check(%b58, %r59, 1, %m59, 1)
    store i64 5, %p
    %r60 = call i64 @not_below(%p)
    %m60 = load i64 %p
    %b60 = call i64 @check(%b59, %r60, 1, %m60, 2)
    store i64 6, %p
    %r61 = call i64 @not_below(%p)
    %m61 = load i64 %p
    %b61 = call i64 @check(%b60, %r61, 1, %m61, 3)
    store i64 9, %p
    %r62 = call i64 @not_below(%p)
    %m62 = load i64 %p
    %b62 = call i64 @check(%b61, %r62, 1, %m62, 6)
    store i64 10, %p
    %r63 = call i64 @not_below(%p)
    %m63 = load i64 %p
    %b63 = call i64 @check(%b62, %r63, 1, %m63, 7)
    store i64 11, %p
    %r64 = call i64 @not_below(%p)
    %m64 = load i64 %p
    %b64 = call i64 @check(%b63, %r64, 1, %m64, 8)
    store i64 9223372036854775806, %p
    %r65 = call i64 @not_below(%p)
    %m65 = load i64 %p
    %b65 = call i64 @check(%b64, %r65, 1, %m65, 9223372036854775803)
    store i64 9223372036854775807, %p
    %r66 = call i64 @not_below(%p)
    %m66 = load i64 %p
    %b66 = call i64 @check(%b65, %r66, 1, %m66, 9223372036854775804)
    store i64 -9223372036854775808, %p
    %r67 = call i64 @not_below(%p)
    %m67 = load i64 %p
    %b67 = call i64 @check(%b66, %r67, 2, %m67, 9223372036854775805)
    store i64 -9223372036854775807, %p
    %r68 = call i64 @not_below(%p)
    %m68 = load i64 %p
    %b68 = call i64 @check(%b67, %r68, 2, %m68, 9223372036854775806)
    store i64 -5, %p
    %r69 = call i64 @not_below(%p)
    %m69 = load i64 %p
    %b69 = call i64 @check(%b68, %r69, 2, %m69, -8)
    store i64 -4, %p
    %r70 = call i64 @not_below(%p)
    %m70 = load i64 %p
    %b70 = call i64 @check(%b69, %r70, 2, %m70, -7)
    store i64 -2, %p
    %r71 = call i64 @not_below(%p)
    %m71 = load i64 %p
    %b71 = call i64 @check(%b70, %r71, 2, %m71, -5)
    store i64 -1, %p
    %r72 = call i64 @not_below(%p)
    %m72 = load i64 %p
    %b72 = call i64 @check(%b71, %r72, 2, %m72, -4)
    store i64 0, %p
    %r73 = call i64 @at_most(%p)
    %m73 = load i64 %p
    %b73 = call i64 @check(%b72, %r73, 2, %m73, 4)
    store i64 1, %p
    %r74 = call i64 @at_most(%p)
    %m74 = load i64 %p
    %b74 = call i64 @check(%b73, %r74, 2, %m74, 5)
    store i64 2, %p
    %r75 = call i64 @at_most(%p)
    %m75 = load i64 %p
    %b75 = call i64 @check(%b74, %r75, 2, %m75, 6)
    store i64 3, %p
    %r76 = call i64 @at_most(%p)
    %m76 = load i64 %p
    %b76 = call i64 @check(%b75, %r76, 2, %m76, 7)
    store i64 4, %p
    %r77 = call i64 @at_most(%p)
    %m77 = load i64 %p
    %b77 = call i64 @check(%b76, %r77, 2, %m77, 8)
    store i64 5, %p
    %r78 = call i64 @at_most(%p)
    %m78 = load i64 %p
    %b78 = call i64 @check(%b77, %r78, 2, %m78, 9)
    store i64 6, %p
    %r79 = call i64 @at_most(%p)
    %m79 = load i64 %p
    %b79 = call i64 @check(%b78, %r79, 2, %m79, 10)
    store i64 9, %p
    %r80 = call i64 @at_most(%p)
    %m80 = load i64 %p
    %b80 = call i64 @check(%b79, %r80, 2, %m80, 13)
    store i64 10, %p
    %r81 = call i64 @at_most(%p)
    %m81 = load i64 %p
    %b81 = call i64 @check(%b80, %r81, 2, %m81, 14)
    store i64 11, %p
    %r82 = call i64 @at_most(%p)
    %m82 = load i64 %p
    %b82 = call i64 @check(%b81, %r82, 2, %m82, 15)
    store i64 9223372036854775806, %p
    %r83 = call i64 @at_most(%p)
    %m83 = load i64 %p
    %b83 = call i64 @check(%b82, %r83, 2, %m83, -9223372036854775806)
    store i64 9223372036854775807, %p
    %r84 = call i64 @at_most(%p)
    %m84 = load i64 %p
    %b84 = call i64 @check(%b83, %r84, 2, %m84, -9223372036854775805)
    store i64 -9223372036854775808, %p
    %r85 = call i64 @at_most(%p)
    %m85 = load i64 %p
    %b85 = call i64 @check(%b84, %r85, 1, %m85, -9223372036854775804)
    store i64 -9223372036854775807, %p
    %r86 = call i64 @at_most(%p)
    %m86 = load i64 %p
    %b86 = call i64 @check(%b85, %r86, 1, %m86, -9223372036854775803)
    store i64 -5, %p
    %r87 = call i64 @at_most(%p)
    %m87 = load i64 %p
    %b87 = call i64 @check(%b86, %r87, 1, %m87, -1)
    store i64 -4, %p
    %r88 = call i64 @at_most(%p)
    %m88 = load i64 %p
    %b88 = call i64 @check(%b87, %r88, 1, %m88, 0)
    store i64 -2, %p
    %r89 = call i64 @at_most(%p)
    %m89 = load i64 %p
    %b89 = call i64 @check(%b88, %r89, 2, %m89, 2)
    store i64 -1, %p
    %r90 = call i64 @at_most(%p)
    %m90 = load i64 %p
    %b90 = call i64 @check(%b89, %r90, 2, %m90, 3)
    store i32 0, %p
    %r91 = call i64 @above(%p)
    %m91 = load i32 %p
    %w91 = convert sext i64 i32 %m91
    %b91 = call i64 @check(%b90, %r91, 2, %w91, -10)
    store i32 1, %p
    %r92 = call i64 @above(%p)
    %m92 = load i32 %p
    %w92 = convert sext i64 i32 %m92
    %b92 = call i64 @check(%b91, %r92, 2, %w92, -9)
    store i32 2, %p
    %r93 = call i64 @above(%p)
    %m93 = load i32 %p
    %w93 = convert sext i64 i32 %m93
    %b93 = call i64 @check(%b92, %r93, 2, %w93, -8)
    store i32 3, %p
    %r94 = call i64 @above(%p)
    %m94 = load i32 %p
    %w94 = convert sext i64 i32 %m94
    %b94 = call i64 @check(%b93, %r94, 2, %w94, -7)
    store i32 4, %p
    %r95 = call i64 @above(%p)
    %m95 = load i32 %p
    %w95 = convert sext i64 i32 %m95
    %b95 = call i64 @check(%b94, %r95, 2, %w95, -6)
    store i32 5, %p
    %r96 = call i64 @above(%p)
    %m96 = load i32 %p
    %w96 = convert sext i64 i32 %m96
    %b96 = call i64 @check(%b95, %r96, 2, %w96, -5)
    store i32 6, %p
    %r97 = call i64 @above(%p)
    %m97 = load i32 %p
    %w97 = convert sext i64 i32 %m97
    %b97 = call i64 @check(%b96, %r97, 2, %w97, -4)
    store i32 9, %p
    %r98 = call i64 @above(%p)
    %m98 = load i32 %p
    %w98 = convert sext i64 i32 %m98
    %b98 = call i64 @check(%b97, %r98, 2, %w98, -1)
    store i32 10, %p
    %r99 = call i64 @above(%p)
    %m99 = load i32 %p
    %w99 = convert sext i64 i32 %m99
    %b99 = call i64 @check(%b98, %r99, 1, %w99, 0)
    store i32 11, %p
    %r100 = call i64 @above(%p)
    %m100 = load i32 %p
    %w100 = convert sext i64 i32 %m100
    %b100 = call i64 @check(%b99, %r100, 1, %w100, 1)
    store i32 2147483646, %p
    %r101 = call i64 @above(%p)
    %m101 = load i32 %p
    %w101 = convert sext i64 i32 %m101
    %b101 = call i64 @check(%b100, %r101, 1, %w101, 2147483636)
    store i32 2147483647, %p
    %r102 = call i64 @above(%p)
    %m102 = load i32 %p
    %w102 = convert sext i64 i32 %m102
    %b102 = call i64 @check(%b101, %r102, 1, %w102, 2147483637)
    store i32 -2147483648, %p
    %r103 = call i64 @above(%p)
    %m103 = load i32 %p
    %w103 = convert sext i64 i32 %m103
    %b103 = call i64 @check(%b102, %r103, 2, %w103, 2147483638)
    store i32 -2147483647, %p
    %r104 = call i64 @above(%p)
    %m104 = load i32 %p
    %w104 = convert sext i64 i32 %m104
    %b104 = call i64 @check(%b103, %r104, 2, %w104, 2147483639)
    store i32 -5, %p
    %r105 = call i64 @above(%p)
    %m105 = load i32 %p
    %w105 = convert sext i64 i32 %m105
    %b105 = call i64 @check(%b104, %r105, 2, %w105, -15)
    store i32 -4, %p
    %r106 = call i64 @above(%p)
    %m106 = load i32 %p
    %w106 = convert sext i64 i32 %m106
    %b106 = call i64 @check(%b105, %r106, 2, %w106, -14)
    store i32 -2, %p
    %r107 = call i64 @above(%p)
    %m107 = load i32 %p
    %w107 = convert sext i64 i32 %m107
    %b107 = call i64 @check(%b106, %r107, 2, %w107, -12)
    store i32 -1, %p
    %r108 = call i64 @above(%p)
    %m108 = load i32 %p
    %w108 = convert sext i64 i32 %m108
    %b108 = call i64 @check(%b107, %r108, 2, %w108, -11)
    store i16 0, %p
    %r109 = call i64 @half(%p)
    %m109 = load i16 %p
    %w109 = convert sext i64 i16 %m109
    %b109 = call i64 @check(%b108, %r109, 2, %w109, 1)
    store i16 1, %p
    %r110 = call i64 @half(%p)
    %m110 = load i16 %p
    %w110 = convert sext i64 i16 %m110
    %b110 = call i64 @check(%b109, %r110, 2, %w110, 2)
    store i16 2, %p
    %r111 = call i64 @half(%p)
    %m111 = load i16 %p
    %w111 = convert sext i64 i16 %m111
    %b111 = call i64 @check(%b110, %r111, 2, %w111, 3)
    store i16 3, %p
    %r112 = call i64 @half(%p)
    %m112 = load i16 %p
    %w112 = convert sext i64 i16 %m112
    %b112 = call i64 @check(%b111, %r112, 2, %w112, 4)
    store i16 4, %p
    %r113 = call i64 @half(%p)
    %m113 = load i16 %p
    %w113 = convert sext i64 i16 %m113
    %b113 = call i64 @check(%b112, %r113, 2, %w113, 5)
    store i16 5, %p
    %r114 = call i64 @half(%p)
    %m114 = load i16 %p
    %w114 = convert sext i64 i16 %m114
    %b114 = call i64 @check(%b113, %r114, 2, %w114, 6)
    store i16 6, %p
    %r115 = call i64 @half(%p)
    %m115 = load i16 %p
    %w115 = convert sext i64 i16 %m115
    %b115 = call i64 @check(%b114, %r115, 2, %w115, 7)
    store i16 9, %p
    %r116 = call i64 @half(%p)
    %m116 = load i16 %p
    %w116 = convert sext i64 i16 %m116
    %b116 = call i64 @check(%b115, %r116, 2, %w116, 10)
    store i16 10, %p
    %r117 = call i64 @half(%p)
    %m117 = load i16 %p
    %w117 = convert sext i64 i16 %m117
    %b117 = call i64 @check(%b116, %r117, 2, %w117, 11)
    store i16 11, %p
    %r118 = call i64 @half(%p)
    %m118 = load i16 %p
    %w118 = convert sext i64 i16 %m118
    %b118 = call i64 @check(%b117, %r118, 2, %w118, 12)
    store i16 32766, %p
    %r119 = call i64 @half(%p)
    %m119 = load i16 %p
    %w119 = convert sext i64 i16 %m119
    %b119 = call i64 @check(%b118, %r119, 2, %w119, 32767)
    store i16 32767, %p
    %r120 = call i64 @half(%p)
    %m120 = load i16 %p
    %w120 = convert sext i64 i16 %m120
    %b120 = call i64 @check(%b119, %r120, 2, %w120, -32768)
    store i16 -32768, %p
    %r121 = call i64 @half(%p)
    %m121 = load i16 %p
    %w121 = convert sext i64 i16 %m121
    %b121 = call i64 @check(%b120, %r121, 1, %w121, -32767)
    store i16 -32767, %p
    %r122 = call i64 @half(%p)
    %m122 = load i16 %p
    %w122 = convert sext i64 i16 %m122
    %b122 = call i64 @check(%b121, %r122, 1, %w122, -32766)
    store i16 -5, %p
    %r123 = call i64 @half(%p)
    %m123 = load i16 %p
    %w123 = convert sext i64 i16 %m123
    %b123 = call i64 @check(%b122, %r123, 1, %w123, -4)
    store i16 -4, %p
    %r124 = call i64 @half(%p)
    %m124 = load i16 %p
    %w124 = convert sext i64 i16 %m124
    %b124 = call i64 @check(%b123, %r124, 1, %w124, -3)
    store i16 -2, %p
    %r125 = call i64 @half(%p)
    %m125 = load i16 %p
    %w125 = convert sext i64 i16 %m125
    %b125 = call i64 @check(%b124, %r125, 1, %w125, -1)
    store i16 -1, %p
    %r126 = call i64 @half(%p)
    %m126 = load i16 %p
    %w126 = convert sext i64 i16 %m126
    %b126 = call i64 @check(%b125, %r126, 1, %w126, 0)
    store i8 0, %p
    %r127 = call i64 @byte(%p)
    %m127 = load i8 %p
    %w127 = convert sext i64 i8 %m127
    %b127 = call i64 @check(%b126, %r127, 1, %w127, -1)
    store i8 1, %p
    %r128 = call i64 @byte(%p)
    %m128 = load i8 %p
    %w128 = convert sext i64 i8 %m128
    %b128 = call i64 @check(%b127, %r128, 2, %w128, 0)
    store i8 2, %p
    %r129 = call i64 @byte(%p)
    %m129 = load i8 %p
    %w129 = convert sext i64 i8 %m129
    %b129 = call i64 @check(%b128, %r129, 2, %w129, 1)
    store i8 3, %p
    %r130 = call i64 @byte(%p)
    %m130 = load i8 %p
    %w130 = convert sext i64 i8 %m130
    %b130 = call i64 @check(%b129, %r130, 2, %w130, 2)
    store i8 4, %p
    %r131 = call i64 @byte(%p)
    %m131 = load i8 %p
    %w131 = convert sext i64 i8 %m131
    %b131 = call i64 @check(%b130, %r131, 2, %w131, 3)
    store i8 5, %p
    %r132 = call i64 @byte(%p)
    %m132 = load i8 %p
    %w132 = convert sext i64 i8 %m132
    %b132 = call i64 @check(%b131, %r132, 2, %w132, 4)
    store i8 6, %p
    %r133 = call i64 @byte(%p)
    %m133 = load i8 %p
    %w133 = convert sext i64 i8 %m133
    %b133 = call i64 @check(%b132, %r133, 2, %w133, 5)
    store i8 9, %p
    %r134 = call i64 @byte(%p)
    %m134 = load i8 %p
    %w134 = convert sext i64 i8 %m134
    %b134 = call i64 @check(%b133, %r134, 2, %w134, 8)
    store i8 10, %p
    %r135 = call i64 @byte(%p)
    %m135 = load i8 %p
    %w135 = convert sext i64 i8 %m135
    %b135 = call i64 @check(%b134, %r135, 2, %w135, 9)
    store i8 11, %p
    %r136 = call i64 @byte(%p)
    %m136 = load i8 %p
    %w136 = convert sext i64 i8 %m136
    %b136 = call i64 @check(%b135, %r136, 2, %w136, 10)
    store i8 126, %p
    %r137 = call i64 @byte(%p)
    %m137 = load i8 %p
    %w137 = convert sext i64 i8 %m137
    %b137 = call i64 @check(%b136, %r137, 2, %w137, 125)
    store i8 127, %p
    %r138 = call i64 @byte(%p)
    %m138 = load i8 %p
    %w138 = convert sext i64 i8 %m138
    %b138 = call i64 @check(%b137, %r138, 2, %w138, 126)
    store i8 -128, %p
    %r139 = call i64 @byte(%p)
    %m139 = load i8 %p
    %w139 = convert sext i64 i8 %m139
    %b139 = call i64 @check(%b138, %r139, 1, %w139, 127)
    store i8 -127, %p
    %r140 = call i64 @byte(%p)
    %m140 = load i8 %p
    %w140 = convert sext i64 i8 %m140
    %b140 = call i64 @check(%b139, %r140, 1, %w140, -128)
    store i8 -5, %p
    %r141 = call i64 @byte(%p)
    %m141 = load i8 %p
    %w141 = convert sext i64 i8 %m141
    %b141 = call i64 @check(%b140, %r141, 1, %w141, -6)
    store i8 -4, %p
    %r142 = call i64 @byte(%p)
    %m142 = load i8 %p
    %w142 = convert sext i64 i8 %m142
    %b142 = call i64 @check(%b141, %r142, 1, %w142, -5)
    store i8 -2, %p
    %r143 = call i64 @byte(%p)
    %m143 = load i8 %p
    %w143 = convert sext i64 i8 %m143
    %b143 = call i64 @check(%b142, %r143, 1, %w143, -3)
    store i8 -1, %p
    %r144 = call i64 @byte(%p)
    %m144 = load i8 %p
    %w144 = convert sext i64 i8 %m144
    %b144 = call i64 @check(%b143, %r144, 1, %w144, -2)
    store i32 0, %p
    %r145 = call i64 @least_step(%p)
    %m145 = load i32 %p
    %w145 = convert sext i64 i32 %m145
    %b145 = call i64 @check(%b144, %r145, 2, %w145, -2147483648)
    store i32 1, %p
    %r146 = call i64 @least_step(%p)
    %m146 = load i32 %p
    %w146 = convert sext i64 i32 %m146
    %b146 = call i64 @check(%b145, %r146, 2, %w146, -2147483647)
    store i32 2, %p
    %r147 = call i64 @least_step(%p)
    %m147 = load i32 %p
    %w147 = convert sext i64 i32 %m147
    %b147 = call i64 @check(%b146, %r147, 2, %w147, -2147483646)
    store i32 3, %p
    %r148 = call i64 @least_step(%p)
    %m148 = load i32 %p
    %w148 = convert sext i64 i32 %m148
    %b148 = call i64 @check(%b147, %r148, 2, %w148, -2147483645)
    store i32 4, %p
    %r149 = call i64 @least_step(%p)
    %m149 = load i32 %p
    %w149 = convert sext i64 i32 %m149
    %b149 = call i64 @check(%b148, %r149, 2, %w149, -2147483644)
    store i32 5, %p
    %r150 = call i64 @least_step(%p)
    %m150 = load i32 %p
    %w150 = convert sext i64 i32 %m150
    %b150 = call i64 @check(%b149, %r150, 2, %w150, -2147483643)
    store i32 6, %p
    %r151 = call i64 @least_step(%p)
    %m151 = load i32 %p
    %w151 = convert sext i64 i32 %m151
    %b151 = call i64 @check(%b150, %r151, 2, %w151, -2147483642)
    store i32 9, %p
    %r152 = call i64 @least_step(%p)
    %m152 = load i32 %p
    %w152 = convert sext i64 i32 %m152
    %b152 = call i64 @check(%b151, %r152, 2, %w152, -2147483639)
    store i32 10, %p
    %r153 = call i64 @least_step(%p)
    %m153 = load i32 %p
    %w153 = convert sext i64 i32 %m153
    %b153 = call i64 @check(%b152, %r153, 2, %w153, -2147483638)
    store i32 11, %p
    %r154 = call i64 @least_step(%p)
    %m154 = load i32 %p
    %w154 = convert sext i64 i32 %m154
    %b154 = call i64 @check(%b153, %r154, 2, %w154, -2147483637)
    store i32 2147483646, %p
    %r155 = call i64 @least_step(%p)
    %m155 = load i32 %p
    %w155 = convert sext i64 i32 %m155
    %b155 = call i64 @check(%b154, %r155, 2, %w155, -2)
    store i32 2147483647, %p
    %r156 = call i64 @least_step(%p)
    %m156 = load i32 %p
    %w156 = convert sext i64 i32 %m156
    %b156 = call i64 @check(%b155, %r156, 2, %w156, -1)
    store i32 -2147483648, %p
    %r157 = call i64 @least_step(%p)
    %m157 = load i32 %p
    %w157 = convert sext i64 i32 %m157
    %b157 = call i64 @check(%b156, %r157, 2, %w157, 0)
    store i32 -2147483647, %p
    %r158 = call i64 @least_step(%p)
    %m158 = load i32 %p
    %w158 = convert sext i64 i32 %m158
    %b158 = call i64 @check(%b157, %r158, 2, %w158, 1)
    store i32 -5, %p
    %r159 = call i64 @least_step(%p)
    %m159 = load i32 %p
    %w159 = convert sext i64 i32 %m159
    %b159 = call i64 @check(%b158, %r159, 2, %w159, 2147483643)
    store i32 -4, %p
    %r160 = call i64 @least_step(%p)
    %m160 = load i32 %p
    %w160 = convert sext i64 i32 %m160
    %b160 = call i64 @check(%b159, %r160, 2, %w160, 2147483644)
    store i32 -2, %p
    %r161 = call i64 @least_step(%p)
    %m161 = load i32 %p
    %w161 = convert sext i64 i32 %m161
    %b161 = call i64 @check(%b160, %r161, 2, %w161, 2147483646)
    store i32 -1, %p
    %r162 = call i64 @least_step(%p)
    %m162 = load i32 %p
    %w162 = convert sext i64 i32 %m162
    %b162 = call i64 @check(%b161, %r162, 2, %w162, 2147483647)
    store i64 0, %p
    %r163 = call i64 @other_bound(%p)
    %m163 = load i64 %p
    %b163 = call i64 @check(%b162, %r163, 2, %m163, 1)
    store i64 1, %p
    %r164 = call i64 @other_bound(%p)
    %m164 = load i64 %p
    %b164 = call i64 @check(%b163, %r164, 2, %m164, 2)
    store i64 2, %p
    %r165 = call i64 @other_bound(%p)
    %m165 = load i64 %p
    %b165 = call i64 @check(%b164, %r165, 2, %m165, 3)
    store i64 3, %p
    %r166 = call i64 @other_bound(%p)
    %m166 = load i64 %p
    %b166 = call i64 @check(%b165, %r166, 2, %m166, 4)
    store i64 4, %p
    %r167 = call i64 @other_bound(%p)
    %m167 = load i64 %p
    %b167 = call i64 @check(%b166, %r167, 2, %m167, 5)
    store i64 5, %p
    %r168 = call i64 @other_bound(%p)
    %m168 = load i64 %p
    %b168 = call i64 @check(%b167, %r168, 1, %m168, 6)
    store i64 6, %p
    %r169 = call i64 @other_bound(%p)
    %m169 = load i64 %p
    %b169 = call i64 @check(%b168, %r169, 2, %m169, 7)
    store i64 9, %p
    %r170 = call i64 @other_bound(%p)
    %m170 = load i64 %p
    %b170 = call i64 @check(%b169, %r170, 2, %m170, 10)
    store i64 10, %p
    %r171 = call i64 @other_bound(%p)
    %m171 = load i64 %p
    %b171 = call i64 @check(%b170, %r171, 2, %m171, 11)
    store i64 11, %p
    %r172 = call i64 @other_bound(%p)
    %m172 = load i64 %p
    %b172 = call i64 @check(%b171, %r172, 2, %m172, 12)
    store i64 9223372036854775806, %p
    %r173 = call i64 @other_bound(%p)
    %m173 = load i64 %p
    %b173 = call i64 @check(%b172, %r173, 2, %m173, 9223372036854775807)
    store i64 9223372036854775807, %p
    %r174 = call i64 @other_bound(%p)
    %m174 = load i64 %p
    %b174 = call i64 @check(%b173, %r174, 2, %m174, -9223372036854775808)
    store i64 -9223372036854775808, %p
    %r175 = call i64 @other_bound(%p)
    %m175 = load i64 %p
    %b175 = call i64 @check(%b174, %r175, 2, %m175, -9223372036854775807)
    store i64 -9223372036854775807, %p
    %r176 = call i64 @other_bound(%p)
    %m176 = load i64 %p
    %b176 = call i64 @check(%b175, %r176, 2, %m176, -9223372036854775806)
    store i64 -5, %p
    %r177 = call i64 @other_bound(%p)
    %m177 = load i64 %p
    %b177 = call i64 @check(%b176, %r177, 2, %m177, -4)
    store i64 -4, %p
    %r178 = call i64 @other_bound(%p)
    %m178 = load i64 %p
    %b178 = call i64 @check(%b177, %r178, 2, %m178, -3)
    store i64 -2, %p
    %r179 = call i64 @other_bound(%p)
    %m179 = load i64 %p
    %b179 = call i64 @check(%b178, %r179, 2, %m179, -1)
    store i64 -1, %p
    %r180 = call i64 @other_bound(%p)
    %m180 = load i64 %p
    %b180 = call i64 @check(%b179, %r180, 2, %m180, 0)
    store i64 0, %p
    %r181 = call i64 @unsigned_order(%p)
    %m181 = load i64 %p
    %b181 = call i64 @check(%b180, %r181, 1, %m181, -5)
    store i64 1, %p
    %r182 = call i64 @unsigned_order(%p)
    %m182 = load i64 %p
    %b182 = call i64 @check(%b181, %r182, 1, %m182, -4)
    store i64 2, %p
    %r183 = call i64 @unsigned_order(%p)
    %m183 = load i64 %p
    %b183 = call i64 @check(%b182, %r183, 1, %m183, -3)
    store i64 3, %p
    %r184 = call i64 @unsigned_order(%p)
    %m184 = load i64 %p
    %b184 = call i64 @check(%b183, %r184, 1, %m184, -2)
    store i64 4, %p
    %r185 = call i64 @unsigned_order(%p)
    %m185 = load i64 %p
    %b185 = call i64 @check(%b184, %r185, 1, %m185, -1)
    store i64 5, %p
    %r186 = call i64 @unsigned_order(%p)
    %m186 = load i64 %p
    %b186 = call i64 @check(%b185, %r186, 2, %m186, 0)
    store i64 6, %p
    %r187 = call i64 @unsigned_order(%p)
    %m187 = load i64 %p
    %b187 = call i64 @check(%b186, %r187, 2, %m187, 1)
    store i64 9, %p
    %r188 = call i64 @unsigned_order(%p)
    %m188 = load i64 %p
    %b188 = call i64 @check(%b187, %r188, 2, %m188, 4)
    store i64 10, %p
    %r189 = call i64 @unsigned_order(%p)
    %m189 = load i64 %p
    %b189 = call i64 @check(%b188, %r189, 2, %m189, 5)
    store i64 11, %p
    %r190 = call i64 @unsigned_order(%p)
    %m190 = load i64 %p
    %b190 = call i64 @check(%b189, %r190, 2, %m190, 6)
    store i64 9223372036854775806, %p
    %r191 = call i64 @unsigned_order(%p)
    %m191 = load i64 %p
    %b191 = call i64 @check(%b190, %r191, 2, %m191, 9223372036854775801)
    store i64 9223372036854775807, %p
    %r192 = call i64 @unsigned_order(%p)
    %m192 = load i64 %p
    %b192 = call i64 @check(%b191, %r192, 2, %m192, 9223372036854775802)
    store i64 -9223372036854775808, %p
    %r193 = call i64 @unsigned_order(%p)
    %m193 = load i64 %p
    %b193 = call i64 @check(%b192, %r193, 2, %m193, 9223372036854775803)
    store i64 -9223372036854775807, %p
    %r194 = call i64 @unsigned_order(%p)
    %m194 = load i64 %p
    %b194 = call i64 @check(%b193, %r194, 2, %m194, 9223372036854775804)
    store i64 -5, %p
    %r195 = call i64 @unsigned_order(%p)
    %m195 = load i64 %p
    %b195 = call i64 @check(%b194, %r195, 2, %m195, -10)
    store i64 -4, %p
    %r196 = call i64 @unsigned_order(%p)
    %m196 = load i64 %p
    %b196 = call i64 @check(%b195, %r196, 2, %m196, -9)
    store i64 -2, %p
    %r197 = call i64 @unsigned_order(%p)
    %m197 = load i64 %p
    %b197 = call i64 @check(%b196, %r197, 2, %m197, -7)
    store i64 -1, %p
    %r198 = call i64 @unsigned_order(%p)
    %m198 = load i64 %p
    %b198 = call i64 @check(%b197, %r198, 2, %m198, -6)
    store i64 6, %p
    %r199 = call i64 @last_bit(%p, 4)
    %m199 = load i64 %p
    %b199 = call i64 @check(%b198, %r199, 2, %m199, 4)
    store i64 6, %p
    %r200 = call i64 @last_bit(%p, 1)
    %m200 = load i64 %p
    %b200 = call i64 @check(%b199, %r200, 1, %m200, 0)
    store i64 0, %p
    %r201 = call i64 @last_bit(%p, 7)
    %m201 = load i64 %p
    %b201 = call i64 @check(%b200, %r201, 1, %m201, 0)
    store i64 -1, %p
    %r202 = call i64 @last_bit(%p, -2)
    %m202 = load i64 %p
    %b202 = call i64 @check(%b201, %r202, 2, %m202, -2)
    store i64 1, %p
    %r203 = call i64 @last_bit(%p, -2)
    %m203 = load i64 %p
    %b203 = call i64 @check(%b202, %r203, 1, %m203, 0)
    store i64 5, %p
    %r204 = call i64 @old_is_needed(%p)
    %m204 = load i64 %p
    %b204 = call i64 @check(%b203, %r204, 5, %m204, 6)
    store i64 -1, %p
    %r205 = call i64 @old_is_needed(%p)
    %m205 = load i64 %p
    %b205 = call i64 @check(%b204, %r205, 1, %m205, 0)
    store i64 9223372036854775807, %p
    %r206 = call i64 @old_is_needed(%p)
    %m206 = load i64 %p
    %b206 = call i64 @check(%b205, %r206, 9223372036854775807, %m206, -9223372036854775808)
    store i64 5, %p
    %r207 = call i64 @two_counters(%p, %q)
    %m207 = load i64 %p
    %b207 = call i64 @check(%b206, %r207, 2, %m207, 6)
    store i64 -1, %p
    %r208 = call i64 @two_counters(%p, %q)
    %m208 = load i64 %p
    %b208 = call i64 @check(%b207, %r208, 1, %m208, 0)
    %o = load i64 %q
    %last = call i64 @check(%b208, %o, 1, 0, 0)
    %bad = cmp ne i64 %last, 0
    %code = convert zext i64 i1 %bad
    return i64 %code
}
