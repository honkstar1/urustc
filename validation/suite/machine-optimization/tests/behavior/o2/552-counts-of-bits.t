# `popcount`, `lzcnt` and `tzcnt` are defined for every operand: the zeros of a zero
# are as many as the type has bits. `clz` and `ctz`, which are not defined for zero,
# have shorter code on processors without these instructions.
function @popcount_32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary popcount u32 %x
    return u32 %c
}
function @popcount_of_memory_32(%p : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %x = load u32 %p
    %c = unary popcount u32 %x
    return u32 %c
}
function @lzcnt_32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt u32 %x
    return u32 %c
}
function @lzcnt_of_memory_32(%p : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %x = load u32 %p
    %c = unary lzcnt u32 %x
    return u32 %c
}
function @tzcnt_32(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt u32 %x
    return u32 %c
}
function @tzcnt_of_memory_32(%p : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %x = load u32 %p
    %c = unary tzcnt u32 %x
    return u32 %c
}
function @popcount_64(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c = unary popcount i64 %x
    return i64 %c
}
function @popcount_of_memory_64(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    %c = unary popcount i64 %x
    return i64 %c
}
function @lzcnt_64(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c = unary lzcnt i64 %x
    return i64 %c
}
function @lzcnt_of_memory_64(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    %c = unary lzcnt i64 %x
    return i64 %c
}
function @tzcnt_64(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c = unary tzcnt i64 %x
    return i64 %c
}
function @tzcnt_of_memory_64(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    %c = unary tzcnt i64 %x
    return i64 %c
}
# Each answer may be the width, which has one bit more than the answers below it.
function @is_zero(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %l = unary lzcnt i64 %x
    %t = unary tzcnt i64 %x
    %a = cmp eq i64 %l, 64
    %b = cmp eq i64 %t, 64
    %c = binary and i64 %a, %b
    return i64 %c
}
function @main() -> i64 {
  slot $x : obj<8x8>
  block ^entry:
    %p = addr $x
    store u32 0, %p
    %r0 = call u32 @popcount_32(0)
    %n0 = cmp ne u32 %r0, 0
    %b0 = binary or i64 0, %n0
    %r1 = call u32 @popcount_of_memory_32(%p)
    %n1 = cmp ne u32 %r1, 0
    %b1 = binary or i64 %b0, %n1
    %r2 = call u32 @lzcnt_32(0)
    %n2 = cmp ne u32 %r2, 32
    %b2 = binary or i64 %b1, %n2
    %r3 = call u32 @lzcnt_of_memory_32(%p)
    %n3 = cmp ne u32 %r3, 32
    %b3 = binary or i64 %b2, %n3
    %r4 = call u32 @tzcnt_32(0)
    %n4 = cmp ne u32 %r4, 32
    %b4 = binary or i64 %b3, %n4
    %r5 = call u32 @tzcnt_of_memory_32(%p)
    %n5 = cmp ne u32 %r5, 32
    %b5 = binary or i64 %b4, %n5
    store i64 0, %p
    %r6 = call i64 @popcount_64(0)
    %n6 = cmp ne i64 %r6, 0
    %b6 = binary or i64 %b5, %n6
    %r7 = call i64 @popcount_of_memory_64(%p)
    %n7 = cmp ne i64 %r7, 0
    %b7 = binary or i64 %b6, %n7
    %r8 = call i64 @lzcnt_64(0)
    %n8 = cmp ne i64 %r8, 64
    %b8 = binary or i64 %b7, %n8
    %r9 = call i64 @lzcnt_of_memory_64(%p)
    %n9 = cmp ne i64 %r9, 64
    %b9 = binary or i64 %b8, %n9
    %r10 = call i64 @tzcnt_64(0)
    %n10 = cmp ne i64 %r10, 64
    %b10 = binary or i64 %b9, %n10
    %r11 = call i64 @tzcnt_of_memory_64(%p)
    %n11 = cmp ne i64 %r11, 64
    %b11 = binary or i64 %b10, %n11
    store u32 1, %p
    %r12 = call u32 @popcount_32(1)
    %n12 = cmp ne u32 %r12, 1
    %b12 = binary or i64 %b11, %n12
    %r13 = call u32 @popcount_of_memory_32(%p)
    %n13 = cmp ne u32 %r13, 1
    %b13 = binary or i64 %b12, %n13
    %r14 = call u32 @lzcnt_32(1)
    %n14 = cmp ne u32 %r14, 31
    %b14 = binary or i64 %b13, %n14
    %r15 = call u32 @lzcnt_of_memory_32(%p)
    %n15 = cmp ne u32 %r15, 31
    %b15 = binary or i64 %b14, %n15
    %r16 = call u32 @tzcnt_32(1)
    %n16 = cmp ne u32 %r16, 0
    %b16 = binary or i64 %b15, %n16
    %r17 = call u32 @tzcnt_of_memory_32(%p)
    %n17 = cmp ne u32 %r17, 0
    %b17 = binary or i64 %b16, %n17
    store i64 1, %p
    %r18 = call i64 @popcount_64(1)
    %n18 = cmp ne i64 %r18, 1
    %b18 = binary or i64 %b17, %n18
    %r19 = call i64 @popcount_of_memory_64(%p)
    %n19 = cmp ne i64 %r19, 1
    %b19 = binary or i64 %b18, %n19
    %r20 = call i64 @lzcnt_64(1)
    %n20 = cmp ne i64 %r20, 63
    %b20 = binary or i64 %b19, %n20
    %r21 = call i64 @lzcnt_of_memory_64(%p)
    %n21 = cmp ne i64 %r21, 63
    %b21 = binary or i64 %b20, %n21
    %r22 = call i64 @tzcnt_64(1)
    %n22 = cmp ne i64 %r22, 0
    %b22 = binary or i64 %b21, %n22
    %r23 = call i64 @tzcnt_of_memory_64(%p)
    %n23 = cmp ne i64 %r23, 0
    %b23 = binary or i64 %b22, %n23
    store u32 2, %p
    %r24 = call u32 @popcount_32(2)
    %n24 = cmp ne u32 %r24, 1
    %b24 = binary or i64 %b23, %n24
    %r25 = call u32 @popcount_of_memory_32(%p)
    %n25 = cmp ne u32 %r25, 1
    %b25 = binary or i64 %b24, %n25
    %r26 = call u32 @lzcnt_32(2)
    %n26 = cmp ne u32 %r26, 30
    %b26 = binary or i64 %b25, %n26
    %r27 = call u32 @lzcnt_of_memory_32(%p)
    %n27 = cmp ne u32 %r27, 30
    %b27 = binary or i64 %b26, %n27
    %r28 = call u32 @tzcnt_32(2)
    %n28 = cmp ne u32 %r28, 1
    %b28 = binary or i64 %b27, %n28
    %r29 = call u32 @tzcnt_of_memory_32(%p)
    %n29 = cmp ne u32 %r29, 1
    %b29 = binary or i64 %b28, %n29
    store i64 2, %p
    %r30 = call i64 @popcount_64(2)
    %n30 = cmp ne i64 %r30, 1
    %b30 = binary or i64 %b29, %n30
    %r31 = call i64 @popcount_of_memory_64(%p)
    %n31 = cmp ne i64 %r31, 1
    %b31 = binary or i64 %b30, %n31
    %r32 = call i64 @lzcnt_64(2)
    %n32 = cmp ne i64 %r32, 62
    %b32 = binary or i64 %b31, %n32
    %r33 = call i64 @lzcnt_of_memory_64(%p)
    %n33 = cmp ne i64 %r33, 62
    %b33 = binary or i64 %b32, %n33
    %r34 = call i64 @tzcnt_64(2)
    %n34 = cmp ne i64 %r34, 1
    %b34 = binary or i64 %b33, %n34
    %r35 = call i64 @tzcnt_of_memory_64(%p)
    %n35 = cmp ne i64 %r35, 1
    %b35 = binary or i64 %b34, %n35
    store u32 8, %p
    %r36 = call u32 @popcount_32(8)
    %n36 = cmp ne u32 %r36, 1
    %b36 = binary or i64 %b35, %n36
    %r37 = call u32 @popcount_of_memory_32(%p)
    %n37 = cmp ne u32 %r37, 1
    %b37 = binary or i64 %b36, %n37
    %r38 = call u32 @lzcnt_32(8)
    %n38 = cmp ne u32 %r38, 28
    %b38 = binary or i64 %b37, %n38
    %r39 = call u32 @lzcnt_of_memory_32(%p)
    %n39 = cmp ne u32 %r39, 28
    %b39 = binary or i64 %b38, %n39
    %r40 = call u32 @tzcnt_32(8)
    %n40 = cmp ne u32 %r40, 3
    %b40 = binary or i64 %b39, %n40
    %r41 = call u32 @tzcnt_of_memory_32(%p)
    %n41 = cmp ne u32 %r41, 3
    %b41 = binary or i64 %b40, %n41
    store i64 8, %p
    %r42 = call i64 @popcount_64(8)
    %n42 = cmp ne i64 %r42, 1
    %b42 = binary or i64 %b41, %n42
    %r43 = call i64 @popcount_of_memory_64(%p)
    %n43 = cmp ne i64 %r43, 1
    %b43 = binary or i64 %b42, %n43
    %r44 = call i64 @lzcnt_64(8)
    %n44 = cmp ne i64 %r44, 60
    %b44 = binary or i64 %b43, %n44
    %r45 = call i64 @lzcnt_of_memory_64(%p)
    %n45 = cmp ne i64 %r45, 60
    %b45 = binary or i64 %b44, %n45
    %r46 = call i64 @tzcnt_64(8)
    %n46 = cmp ne i64 %r46, 3
    %b46 = binary or i64 %b45, %n46
    %r47 = call i64 @tzcnt_of_memory_64(%p)
    %n47 = cmp ne i64 %r47, 3
    %b47 = binary or i64 %b46, %n47
    store u32 128, %p
    %r48 = call u32 @popcount_32(128)
    %n48 = cmp ne u32 %r48, 1
    %b48 = binary or i64 %b47, %n48
    %r49 = call u32 @popcount_of_memory_32(%p)
    %n49 = cmp ne u32 %r49, 1
    %b49 = binary or i64 %b48, %n49
    %r50 = call u32 @lzcnt_32(128)
    %n50 = cmp ne u32 %r50, 24
    %b50 = binary or i64 %b49, %n50
    %r51 = call u32 @lzcnt_of_memory_32(%p)
    %n51 = cmp ne u32 %r51, 24
    %b51 = binary or i64 %b50, %n51
    %r52 = call u32 @tzcnt_32(128)
    %n52 = cmp ne u32 %r52, 7
    %b52 = binary or i64 %b51, %n52
    %r53 = call u32 @tzcnt_of_memory_32(%p)
    %n53 = cmp ne u32 %r53, 7
    %b53 = binary or i64 %b52, %n53
    store i64 128, %p
    %r54 = call i64 @popcount_64(128)
    %n54 = cmp ne i64 %r54, 1
    %b54 = binary or i64 %b53, %n54
    %r55 = call i64 @popcount_of_memory_64(%p)
    %n55 = cmp ne i64 %r55, 1
    %b55 = binary or i64 %b54, %n55
    %r56 = call i64 @lzcnt_64(128)
    %n56 = cmp ne i64 %r56, 56
    %b56 = binary or i64 %b55, %n56
    %r57 = call i64 @lzcnt_of_memory_64(%p)
    %n57 = cmp ne i64 %r57, 56
    %b57 = binary or i64 %b56, %n57
    %r58 = call i64 @tzcnt_64(128)
    %n58 = cmp ne i64 %r58, 7
    %b58 = binary or i64 %b57, %n58
    %r59 = call i64 @tzcnt_of_memory_64(%p)
    %n59 = cmp ne i64 %r59, 7
    %b59 = binary or i64 %b58, %n59
    store u32 65535, %p
    %r60 = call u32 @popcount_32(65535)
    %n60 = cmp ne u32 %r60, 16
    %b60 = binary or i64 %b59, %n60
    %r61 = call u32 @popcount_of_memory_32(%p)
    %n61 = cmp ne u32 %r61, 16
    %b61 = binary or i64 %b60, %n61
    %r62 = call u32 @lzcnt_32(65535)
    %n62 = cmp ne u32 %r62, 16
    %b62 = binary or i64 %b61, %n62
    %r63 = call u32 @lzcnt_of_memory_32(%p)
    %n63 = cmp ne u32 %r63, 16
    %b63 = binary or i64 %b62, %n63
    %r64 = call u32 @tzcnt_32(65535)
    %n64 = cmp ne u32 %r64, 0
    %b64 = binary or i64 %b63, %n64
    %r65 = call u32 @tzcnt_of_memory_32(%p)
    %n65 = cmp ne u32 %r65, 0
    %b65 = binary or i64 %b64, %n65
    store i64 65535, %p
    %r66 = call i64 @popcount_64(65535)
    %n66 = cmp ne i64 %r66, 16
    %b66 = binary or i64 %b65, %n66
    %r67 = call i64 @popcount_of_memory_64(%p)
    %n67 = cmp ne i64 %r67, 16
    %b67 = binary or i64 %b66, %n67
    %r68 = call i64 @lzcnt_64(65535)
    %n68 = cmp ne i64 %r68, 48
    %b68 = binary or i64 %b67, %n68
    %r69 = call i64 @lzcnt_of_memory_64(%p)
    %n69 = cmp ne i64 %r69, 48
    %b69 = binary or i64 %b68, %n69
    %r70 = call i64 @tzcnt_64(65535)
    %n70 = cmp ne i64 %r70, 0
    %b70 = binary or i64 %b69, %n70
    %r71 = call i64 @tzcnt_of_memory_64(%p)
    %n71 = cmp ne i64 %r71, 0
    %b71 = binary or i64 %b70, %n71
    store u32 2147483648, %p
    %r72 = call u32 @popcount_32(2147483648)
    %n72 = cmp ne u32 %r72, 1
    %b72 = binary or i64 %b71, %n72
    %r73 = call u32 @popcount_of_memory_32(%p)
    %n73 = cmp ne u32 %r73, 1
    %b73 = binary or i64 %b72, %n73
    %r74 = call u32 @lzcnt_32(2147483648)
    %n74 = cmp ne u32 %r74, 0
    %b74 = binary or i64 %b73, %n74
    %r75 = call u32 @lzcnt_of_memory_32(%p)
    %n75 = cmp ne u32 %r75, 0
    %b75 = binary or i64 %b74, %n75
    %r76 = call u32 @tzcnt_32(2147483648)
    %n76 = cmp ne u32 %r76, 31
    %b76 = binary or i64 %b75, %n76
    %r77 = call u32 @tzcnt_of_memory_32(%p)
    %n77 = cmp ne u32 %r77, 31
    %b77 = binary or i64 %b76, %n77
    store i64 2147483648, %p
    %r78 = call i64 @popcount_64(2147483648)
    %n78 = cmp ne i64 %r78, 1
    %b78 = binary or i64 %b77, %n78
    %r79 = call i64 @popcount_of_memory_64(%p)
    %n79 = cmp ne i64 %r79, 1
    %b79 = binary or i64 %b78, %n79
    %r80 = call i64 @lzcnt_64(2147483648)
    %n80 = cmp ne i64 %r80, 32
    %b80 = binary or i64 %b79, %n80
    %r81 = call i64 @lzcnt_of_memory_64(%p)
    %n81 = cmp ne i64 %r81, 32
    %b81 = binary or i64 %b80, %n81
    %r82 = call i64 @tzcnt_64(2147483648)
    %n82 = cmp ne i64 %r82, 31
    %b82 = binary or i64 %b81, %n82
    %r83 = call i64 @tzcnt_of_memory_64(%p)
    %n83 = cmp ne i64 %r83, 31
    %b83 = binary or i64 %b82, %n83
    store u32 4294967295, %p
    %r84 = call u32 @popcount_32(4294967295)
    %n84 = cmp ne u32 %r84, 32
    %b84 = binary or i64 %b83, %n84
    %r85 = call u32 @popcount_of_memory_32(%p)
    %n85 = cmp ne u32 %r85, 32
    %b85 = binary or i64 %b84, %n85
    %r86 = call u32 @lzcnt_32(4294967295)
    %n86 = cmp ne u32 %r86, 0
    %b86 = binary or i64 %b85, %n86
    %r87 = call u32 @lzcnt_of_memory_32(%p)
    %n87 = cmp ne u32 %r87, 0
    %b87 = binary or i64 %b86, %n87
    %r88 = call u32 @tzcnt_32(4294967295)
    %n88 = cmp ne u32 %r88, 0
    %b88 = binary or i64 %b87, %n88
    %r89 = call u32 @tzcnt_of_memory_32(%p)
    %n89 = cmp ne u32 %r89, 0
    %b89 = binary or i64 %b88, %n89
    store i64 4294967295, %p
    %r90 = call i64 @popcount_64(4294967295)
    %n90 = cmp ne i64 %r90, 32
    %b90 = binary or i64 %b89, %n90
    %r91 = call i64 @popcount_of_memory_64(%p)
    %n91 = cmp ne i64 %r91, 32
    %b91 = binary or i64 %b90, %n91
    %r92 = call i64 @lzcnt_64(4294967295)
    %n92 = cmp ne i64 %r92, 32
    %b92 = binary or i64 %b91, %n92
    %r93 = call i64 @lzcnt_of_memory_64(%p)
    %n93 = cmp ne i64 %r93, 32
    %b93 = binary or i64 %b92, %n93
    %r94 = call i64 @tzcnt_64(4294967295)
    %n94 = cmp ne i64 %r94, 0
    %b94 = binary or i64 %b93, %n94
    %r95 = call i64 @tzcnt_of_memory_64(%p)
    %n95 = cmp ne i64 %r95, 0
    %b95 = binary or i64 %b94, %n95
    store i64 4294967296, %p
    %r96 = call i64 @popcount_64(4294967296)
    %n96 = cmp ne i64 %r96, 1
    %b96 = binary or i64 %b95, %n96
    %r97 = call i64 @popcount_of_memory_64(%p)
    %n97 = cmp ne i64 %r97, 1
    %b97 = binary or i64 %b96, %n97
    %r98 = call i64 @lzcnt_64(4294967296)
    %n98 = cmp ne i64 %r98, 31
    %b98 = binary or i64 %b97, %n98
    %r99 = call i64 @lzcnt_of_memory_64(%p)
    %n99 = cmp ne i64 %r99, 31
    %b99 = binary or i64 %b98, %n99
    %r100 = call i64 @tzcnt_64(4294967296)
    %n100 = cmp ne i64 %r100, 32
    %b100 = binary or i64 %b99, %n100
    %r101 = call i64 @tzcnt_of_memory_64(%p)
    %n101 = cmp ne i64 %r101, 32
    %b101 = binary or i64 %b100, %n101
    store i64 -9223372036854775808, %p
    %r102 = call i64 @popcount_64(-9223372036854775808)
    %n102 = cmp ne i64 %r102, 1
    %b102 = binary or i64 %b101, %n102
    %r103 = call i64 @popcount_of_memory_64(%p)
    %n103 = cmp ne i64 %r103, 1
    %b103 = binary or i64 %b102, %n103
    %r104 = call i64 @lzcnt_64(-9223372036854775808)
    %n104 = cmp ne i64 %r104, 0
    %b104 = binary or i64 %b103, %n104
    %r105 = call i64 @lzcnt_of_memory_64(%p)
    %n105 = cmp ne i64 %r105, 0
    %b105 = binary or i64 %b104, %n105
    %r106 = call i64 @tzcnt_64(-9223372036854775808)
    %n106 = cmp ne i64 %r106, 63
    %b106 = binary or i64 %b105, %n106
    %r107 = call i64 @tzcnt_of_memory_64(%p)
    %n107 = cmp ne i64 %r107, 63
    %b107 = binary or i64 %b106, %n107
    store i64 -1, %p
    %r108 = call i64 @popcount_64(-1)
    %n108 = cmp ne i64 %r108, 64
    %b108 = binary or i64 %b107, %n108
    %r109 = call i64 @popcount_of_memory_64(%p)
    %n109 = cmp ne i64 %r109, 64
    %b109 = binary or i64 %b108, %n109
    %r110 = call i64 @lzcnt_64(-1)
    %n110 = cmp ne i64 %r110, 0
    %b110 = binary or i64 %b109, %n110
    %r111 = call i64 @lzcnt_of_memory_64(%p)
    %n111 = cmp ne i64 %r111, 0
    %b111 = binary or i64 %b110, %n111
    %r112 = call i64 @tzcnt_64(-1)
    %n112 = cmp ne i64 %r112, 0
    %b112 = binary or i64 %b111, %n112
    %r113 = call i64 @tzcnt_of_memory_64(%p)
    %n113 = cmp ne i64 %r113, 0
    %b113 = binary or i64 %b112, %n113
    store i64 9223372036854775807, %p
    %r114 = call i64 @popcount_64(9223372036854775807)
    %n114 = cmp ne i64 %r114, 63
    %b114 = binary or i64 %b113, %n114
    %r115 = call i64 @popcount_of_memory_64(%p)
    %n115 = cmp ne i64 %r115, 63
    %b115 = binary or i64 %b114, %n115
    %r116 = call i64 @lzcnt_64(9223372036854775807)
    %n116 = cmp ne i64 %r116, 1
    %b116 = binary or i64 %b115, %n116
    %r117 = call i64 @lzcnt_of_memory_64(%p)
    %n117 = cmp ne i64 %r117, 1
    %b117 = binary or i64 %b116, %n117
    %r118 = call i64 @tzcnt_64(9223372036854775807)
    %n118 = cmp ne i64 %r118, 0
    %b118 = binary or i64 %b117, %n118
    %r119 = call i64 @tzcnt_of_memory_64(%p)
    %n119 = cmp ne i64 %r119, 0
    %b119 = binary or i64 %b118, %n119
    store i64 81985529216486895, %p
    %r120 = call i64 @popcount_64(81985529216486895)
    %n120 = cmp ne i64 %r120, 32
    %b120 = binary or i64 %b119, %n120
    %r121 = call i64 @popcount_of_memory_64(%p)
    %n121 = cmp ne i64 %r121, 32
    %b121 = binary or i64 %b120, %n121
    %r122 = call i64 @lzcnt_64(81985529216486895)
    %n122 = cmp ne i64 %r122, 7
    %b122 = binary or i64 %b121, %n122
    %r123 = call i64 @lzcnt_of_memory_64(%p)
    %n123 = cmp ne i64 %r123, 7
    %b123 = binary or i64 %b122, %n123
    %r124 = call i64 @tzcnt_64(81985529216486895)
    %n124 = cmp ne i64 %r124, 0
    %b124 = binary or i64 %b123, %n124
    %r125 = call i64 @tzcnt_of_memory_64(%p)
    %n125 = cmp ne i64 %r125, 0
    %b125 = binary or i64 %b124, %n125
    %z0 = call i64 @is_zero(0)
    %z1 = call i64 @is_zero(1)
    %z2 = binary xor i64 %z0, 1
    %z3 = binary or i64 %z1, %z2
    %bad = binary or i64 %b125, %z3
    return i64 %bad
}
