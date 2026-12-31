function @filled(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=40], %x : i64, %n : i64) -> void [linkage=c, binding=strong, no_inline=yes] {
  block ^entry:
    %many = cmp ugt i64 %n, 5
    branch %many, ^large, ^small
  block ^small:
    store i64 0, %out
    return void
  block ^large:
    %sum = binary add i64 %x, %n
    store i64 %sum, %out
    %a = index i64 %out, 1
    store i64 %x, %a
    %b = index i64 %out, 4
    store i64 %n, %b
    return void
}
function @twice(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=40], %x : i64) -> void [linkage=c, binding=strong, no_inline=yes] {
  slot $mine : obj<40x8>
  block ^entry:
    %m = addr $mine
    call void @filled(%m, %x, 7)
    %sum = load i64 %m
    call void @filled(%out, %sum, 9)
    %first = load i64 $mine
    %at = index i64 %out, 2
    store i64 %first, %at
    return void
}
function @placed(%p : ptr, %x : i64, %i : i64) -> i64 [linkage=c, binding=strong, no_inline=yes] {
  block ^entry:
    %at = index i64 %p, %i
    %n = load i64 %at
    %y = binary mul i64 %x, %n
    call void @filled(%at, %y, 6)
    return i64 3
}
