# A counted owner that goes out of use in each round. Only the last one is handed on
# by its address, so only that way needs it in memory. Neither the atomic operations
# nor the call in between know where it is.
global @rounds : i64 = 0
global @ended : i64 = 0
global @kept : ptr = 0

function @note() -> void [no_inline=yes, unwind=no] {
  block ^entry:
    %n = load i64 @rounds
    %more = binary add i64 %n, 1
    store i64 %more, @rounds
    return void
}
function @end(%owner : ptr) -> void [binding=internal, no_inline=yes, unwind=no] {
  block ^entry:
    %count = load ptr %owner
    %left = load i64 %count
    %sum = load i64 @ended
    %next = binary add i64 %sum, %left
    %one = binary add i64 %next, 1
    store i64 %one, @ended
    store i64 1, %count
    return void
}
function @owners(%count : ptr, %n : i64) -> void [no_inline=yes] {
  slot $owner : ptr
  block ^entry:
    jump ^round

  block ^round:
    %i = phi i64 [^entry: %n, ^next: %less]
    call void @note()
    %now = atomic_add_fetch i64 %count, 1, 0
    store ptr %count, $owner
    %step = binary or i64 %i, -2
    %left = atomic_add_fetch i64 %count, %step, 3
    branch %left, ^next, ^last

  block ^last:
    %a = addr $owner
    call void @end(%a)
    jump ^next

  block ^next:
    %less = binary sub i64 %i, 1
    %more = cmp ne i64 %less, 0
    branch %more, ^round, ^done

  block ^done:
    return void
}
# Here the address is kept, and the next round reads the owner through it.
function @keep(%owner : ptr) -> void [no_inline=yes, unwind=no] {
  block ^entry:
    store ptr %owner, @kept
    return void
}
function @look() -> i64 [no_inline=yes, unwind=no] {
  block ^entry:
    %p = load ptr @kept
    %some = cmp ne ptr %p, 0
    branch %some, ^read, ^none

  block ^read:
    %v = load i64 %p
    return i64 %v

  block ^none:
    return i64 0
}
function @kept_owners(%count : ptr, %n : i64) -> i64 [no_inline=yes] {
  slot $owner : i64
  block ^entry:
    jump ^round

  block ^round:
    %i = phi i64 [^entry: %n, ^next: %less]
    %sum = phi i64 [^entry: 0, ^next: %added]
    %seen = call i64 @look()
    %added = binary add i64 %sum, %seen
    store i64 %i, $owner
    %left = atomic_add_fetch i64 %count, -1, 3
    branch %left, ^next, ^last

  block ^last:
    %a = addr $owner
    call void @keep(%a)
    jump ^next

  block ^next:
    %less = binary sub i64 %i, 1
    %more = cmp ne i64 %less, 0
    branch %more, ^round, ^done

  block ^done:
    store ptr 0, @kept
    return i64 %added
}
function @main() -> i64 {
  slot $count : i64
  block ^entry:
    %count = addr $count
    store i64 2, %count
    call void @owners(%count, 7)
    %c = load i64 %count
    %rounds = load i64 @rounds
    %ended = load i64 @ended
    %x0 = binary xor i64 %c, 1
    %x1 = binary xor i64 %rounds, 7
    %x2 = binary xor i64 %ended, 2
    store i64 3, %count
    %sum = call i64 @kept_owners(%count, 7)
    %c2 = load i64 %count
    %x3 = binary xor i64 %sum, 14
    %x4 = binary xor i64 %c2, -4
    %o1 = binary or i64 %x0, %x1
    %o2 = binary or i64 %x2, %x3
    %o3 = binary or i64 %o1, %o2
    %all = binary or i64 %o3, %x4
    %bad = cmp ne i64 %all, 0
    %code = convert zext i64 i1 %bad
    return i64 %code
}
