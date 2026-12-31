# A constant of 16 bits in an instruction with the prefix for 16 bits stalls the
# decoder. A number that fills its register can be compared in 32 bits: one from
# a load (@below), one behind a mask (@masked) and one with a sign (@signed).
# Nobody knows the upper bits of a parameter (@parameter), and @wrapped looks at
# the sign of a number that was loaded without one. All numbers have a second
# reader, or the comparison would read memory itself.
global @numbers : obj<12x2> [binding=internal] = {
  i16 16127
  i16 16128
  i16 -1
  i16 -32768
  i16 -1000
  i16 1000
}

function @below(%p : ptr, %q : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %x = load u16 %p
    %c = cmp ult u16 %x, 16128
    branch %c, ^yes, ^no
  block ^yes:
    store u16 %x, %q
    return i32 1
  block ^no:
    return i32 0
}

function @masked(%p : ptr, %q : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %x = load u16 %p
    %y = binary and u16 %x, 16383
    %c = cmp ugt u16 %y, 16127
    branch %c, ^yes, ^no
  block ^yes:
    store u16 %y, %q
    return i32 1
  block ^no:
    return i32 0
}

function @signed(%p : ptr, %q : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %x = load i16 %p
    %c = cmp lt i16 %x, 1000
    branch %c, ^yes, ^no
  block ^yes:
    store i16 %x, %q
    return i32 1
  block ^no:
    return i32 0
}

function @parameter(%x : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %y = convert trunc u16 i64 %x
    %c = cmp ult u16 %y, 16128
    branch %c, ^yes, ^no
  block ^yes:
    return i32 1
  block ^no:
    return i32 0
}

function @wrapped(%p : ptr, %q : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %x = load u16 %p
    %y = copy i16 %x
    %c = cmp lt i16 %y, 1000
    branch %c, ^yes, ^no
  block ^yes:
    store i16 %y, %q
    return i32 1
  block ^no:
    return i32 0
}

function @main() -> i32 [role=entry] {
  slot $out : obj<2x2>
  block ^entry:
    %out = addr $out
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi i64 [^entry: 0, ^loop: %new]
    %p = index i16 @numbers, %i
    %wide = load i16 %p
    %x = convert sext i64 i16 %wide
    %up = binary add i64 %x, 1310720
    %a = call i32 @below(%p, %out)
    %b = call i32 @masked(%p, %out)
    %c = call i32 @signed(%p, %out)
    %d = call i32 @parameter(%up)
    %e = call i32 @wrapped(%p, %out)
    %b2 = binary shl i32 %b, 1
    %c2 = binary shl i32 %c, 2
    %d2 = binary shl i32 %d, 3
    %e2 = binary shl i32 %e, 4
    %ab = binary or i32 %a, %b2
    %abc = binary or i32 %ab, %c2
    %abcd = binary or i32 %abc, %d2
    %all = binary or i32 %abcd, %e2
    %w = convert zext i64 i32 %all
    %s = binary mul i64 %sum, 32
    %new = binary add i64 %s, %w
    %next = binary add i64 %i, 1
    %again = cmp ult i64 %next, 6
    branch %again, ^loop, ^done
  block ^done:
    %ok = cmp eq i64 %new, 304829065
    branch %ok, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
