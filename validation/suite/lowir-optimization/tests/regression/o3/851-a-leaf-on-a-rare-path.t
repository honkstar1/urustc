declare function @enlarge(%v : ptr, %n : i64) -> void [linkage=c, cold=yes]
function @least(%size : i64) -> i64 [binding=internal] {
  block ^entry:
    %one = cmp eq i64 %size, 1
    branch %one, ^byte, ^other
  block ^other:
    %small = cmp ule i64 %size, 1024
    branch %small, ^few, ^single
  block ^single:
    return i64 1
  block ^few:
    return i64 4
  block ^byte:
    return i64 8
}
function @checked(%size : i64) -> i64 [binding=internal] {
  block ^entry:
    %zero = cmp eq i64 %size, 0
    branch %zero, ^report, ^fine
  block ^report:
    call void @enlarge(0, 0)
    jump ^fine
  block ^fine:
    %r = binary mul i64 %size, 3
    return i64 %r
}
function @digits(%size : i64) -> i64 [binding=internal] {
  block ^entry:
    jump ^again
  block ^again:
    %n = phi i64 [^entry: %size, ^again: %next]
    %count = phi i64 [^entry: 0, ^again: %more]
    %next = binary udiv i64 %n, 10
    %more = binary add i64 %count, 1
    %left = cmp ne i64 %next, 0
    branch %left, ^again, ^done
  block ^done:
    return i64 %more
}
function @grow(%v : ptr, %size : i64) -> i64 [linkage=c, binding=strong] {
  block ^entry:
    %old = load i64 %v
    %over = cmp lt i64 %old, 0
    branch %over, ^full, ^more
  block ^full:
    return i64 0
  block ^more:
    %double = binary mul i64 %old, 2
    %n = call i64 @least(%size)
    %less = cmp ult i64 %n, %double
    %new = select i64 %less, %double, %n
    call void @enlarge(%v, %new)
    return i64 %new
}
function @grow_other(%v : ptr, %size : i64) -> i64 [linkage=c, binding=strong] {
  block ^entry:
    %over = cmp lt i64 %size, 0
    branch %over, ^full, ^more
  block ^full:
    return i64 0
  block ^more:
    %n = call i64 @least(%size)
    %m = call i64 @checked(%size)
    %d = call i64 @digits(%size)
    %a = binary add i64 %n, %m
    %new = binary add i64 %a, %d
    call void @enlarge(%v, %new)
    return i64 %new
}
function @seen(%size : i64) -> i64 [linkage=c, binding=strong] {
  block ^entry:
    %over = cmp lt i64 %size, 0
    branch %over, ^full, ^more
  block ^full:
    return i64 0
  block ^more:
    %m = call i64 @checked(%size)
    %d = call i64 @digits(%m)
    call void @enlarge(0, %d)
    return i64 %d
}
