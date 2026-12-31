# A mask that only a branch reads needs no register: `test` takes the number and
# the mask, also if other work stands between the two (@far, @loaded). A mask of
# 32 bits that another block tests as a word is zero as a word if it is zero in
# 32 bits (@other_block), whatever its top bit is.
function @far(%x : i64, %p : ptr, %q : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %m = binary and i64 %x, 2147483648
    %a = copy i64 %q
    store i64 %x, %p
    branch %m, ^yes, ^no
  block ^yes:
    store i64 %a, %p
    return i32 1
  block ^no:
    return i32 0
}

function @loaded(%p : ptr, %q : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    %m = binary and i64 %x, 1073741824
    store i64 0, %p
    branch %m, ^yes, ^no
  block ^yes:
    store i64 %x, %q
    return i32 1
  block ^no:
    return i32 0
}

function @other_block(%x : u32, %p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %m = binary and u32 %x, 2415919104
    %w = convert zext i64 u32 %m
    branch %w, ^yes, ^no
  block ^yes:
    store i64 %w, %p
    return i64 %w
  block ^no:
    return i64 0
}

function @main() -> i32 [role=entry] {
  slot $a : i64
  slot $b : i64
  block ^entry:
    %a = addr $a
    %b = addr $b
    %f1 = call i32 @far(2147483649, %a, %b)
    %f2 = call i32 @far(2147483647, %a, %b)
    %f3 = call i32 @far(4294967296, %a, %b)
    store i64 1073741827, %a
    %l1 = call i32 @loaded(%a, %b)
    %l2 = call i32 @loaded(%a, %b)
    %kept = load i64 %b
    %o1 = call i64 @other_block(2147483648, %b)
    %o2 = call i64 @other_block(268435456, %b)
    %o3 = call i64 @other_block(1879048191, %b)
    %f2b = binary shl i32 %f2, 1
    %f3b = binary shl i32 %f3, 2
    %l1b = binary shl i32 %l1, 3
    %l2b = binary shl i32 %l2, 4
    %s1 = binary or i32 %f1, %f2b
    %s2 = binary or i32 %f3b, %l1b
    %s3 = binary or i32 %s1, %s2
    %s4 = binary or i32 %s3, %l2b
    %bits = cmp eq i32 %s4, 9
    %k = cmp eq i64 %kept, 1073741827
    %c1 = cmp eq i64 %o1, 2147483648
    %c2 = cmp eq i64 %o2, 268435456
    %c3 = cmp eq i64 %o3, 0
    %n1 = select i32 %bits, 0, 1
    %n2 = select i32 %k, 0, 2
    %n3 = select i32 %c1, 0, 4
    %n4 = select i32 %c2, 0, 8
    %n5 = select i32 %c3, 0, 16
    %t1 = binary or i32 %n1, %n2
    %t2 = binary or i32 %n3, %n4
    %t3 = binary or i32 %t1, %t2
    %t4 = binary or i32 %t3, %n5
    return i32 %t4
}
