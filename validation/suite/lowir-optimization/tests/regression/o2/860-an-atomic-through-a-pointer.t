# The address of a local was given away, so an atomic operation can reach the local
# through a pointer. What was stored there has to be in place by then, even if only
# one way behind the next branch reads the local by its name.
global @held : ptr = 0

function @give_away(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    store ptr %p, @held
    return void
}
function @added(%v : i64, %out : ptr) -> i64 [no_inline=yes] {
  slot $local : i64
  block ^entry:
    %a = addr $local
    call void @give_away(%a)
    %p = load ptr @held
    store i64 %v, $local
    %seen = atomic_add_fetch i64 %p, 5, 5
    store i64 %seen, %out
    %named = cmp eq i64 %v, 7
    branch %named, ^by_name, ^end

  block ^by_name:
    %r = load i64 $local
    return i64 %r

  block ^end:
    return i64 0
}
function @swapped(%v : i64, %out : ptr) -> i64 [no_inline=yes] {
  slot $local : i64
  block ^entry:
    %a = addr $local
    call void @give_away(%a)
    %p = load ptr @held
    store i64 %v, $local
    %seen = atomic_exchange i64 %p, 5, 5
    store i64 %seen, %out
    %named = cmp eq i64 %v, 7
    branch %named, ^by_name, ^end

  block ^by_name:
    %r = load i64 $local
    return i64 %r

  block ^end:
    return i64 0
}
function @loaded(%v : i64, %out : ptr) -> i64 [no_inline=yes] {
  slot $local : i64
  block ^entry:
    %a = addr $local
    call void @give_away(%a)
    %p = load ptr @held
    store i64 %v, $local
    %seen = atomic_load i64 %p, 2
    store i64 %seen, %out
    %named = cmp eq i64 %v, 7
    branch %named, ^by_name, ^end

  block ^by_name:
    %r = load i64 $local
    return i64 %r

  block ^end:
    return i64 0
}
function @stored(%v : i64, %out : ptr) -> i64 [no_inline=yes] {
  slot $local : i64
  block ^entry:
    %a = addr $local
    call void @give_away(%a)
    %p = load ptr @held
    store i64 %v, $local
    atomic_store i64 5, %p, 5
    %seen = copy i64 1
    store i64 %seen, %out
    %named = cmp eq i64 %v, 7
    branch %named, ^by_name, ^end

  block ^by_name:
    %r = load i64 $local
    return i64 %r

  block ^end:
    return i64 0
}
function @main() -> i64 {
  slot $out : i64
  block ^entry:
    %out = addr $out
    %all0 = copy i64 0
    %r1 = call i64 @added(7, %out)
    %s1 = load i64 %out
    %x1 = binary xor i64 %r1, 12
    %y1 = binary xor i64 %s1, 12
    %z1 = binary or i64 %x1, %y1
    %all1 = binary or i64 %all0, %z1
    %r2 = call i64 @added(8, %out)
    %s2 = load i64 %out
    %x2 = binary xor i64 %r2, 0
    %y2 = binary xor i64 %s2, 13
    %z2 = binary or i64 %x2, %y2
    %all2 = binary or i64 %all1, %z2
    %r3 = call i64 @swapped(7, %out)
    %s3 = load i64 %out
    %x3 = binary xor i64 %r3, 5
    %y3 = binary xor i64 %s3, 7
    %z3 = binary or i64 %x3, %y3
    %all3 = binary or i64 %all2, %z3
    %r4 = call i64 @swapped(8, %out)
    %s4 = load i64 %out
    %x4 = binary xor i64 %r4, 0
    %y4 = binary xor i64 %s4, 8
    %z4 = binary or i64 %x4, %y4
    %all4 = binary or i64 %all3, %z4
    %r5 = call i64 @loaded(7, %out)
    %s5 = load i64 %out
    %x5 = binary xor i64 %r5, 7
    %y5 = binary xor i64 %s5, 7
    %z5 = binary or i64 %x5, %y5
    %all5 = binary or i64 %all4, %z5
    %r6 = call i64 @loaded(8, %out)
    %s6 = load i64 %out
    %x6 = binary xor i64 %r6, 0
    %y6 = binary xor i64 %s6, 8
    %z6 = binary or i64 %x6, %y6
    %all6 = binary or i64 %all5, %z6
    %r7 = call i64 @stored(7, %out)
    %s7 = load i64 %out
    %x7 = binary xor i64 %r7, 5
    %y7 = binary xor i64 %s7, 1
    %z7 = binary or i64 %x7, %y7
    %all7 = binary or i64 %all6, %z7
    %r8 = call i64 @stored(8, %out)
    %s8 = load i64 %out
    %x8 = binary xor i64 %r8, 0
    %y8 = binary xor i64 %s8, 1
    %z8 = binary or i64 %x8, %y8
    %all8 = binary or i64 %all7, %z8
    %bad = cmp ne i64 %all8, 0
    %code = convert zext i64 i1 %bad
    return i64 %code
}
