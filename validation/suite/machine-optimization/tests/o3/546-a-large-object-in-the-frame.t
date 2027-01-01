# A large object is copied with vectors. In a frame that starts at a multiple of
# sixteen, such an object can start at one too, whatever lies beside it, and no
# vector of sixteen bytes then crosses a cache line.
global @sum : i64 [binding=internal] = zero

# Returns how far the address is from a multiple of sixteen.
function @past_sixteen(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %n = copy i64 %p
    %past = binary and i64 %n, 15
    %first = load i64 %p
    %old = load i64 @sum
    %new = binary add i64 %old, %first
    store i64 %new, @sum
    return i64 %past
}

function @one(%from : ptr) -> i64 [no_inline=yes] {
  slot $word : i64
  slot $large : obj<1160x8>
  block ^entry:
    store volatile i64 3, $word
    %large = addr $large
    copyobj 1160x8 %from, %large
    %past = call i64 @past_sixteen(%large)
    %w = load volatile i64 $word
    %three = binary sub i64 %w, 3
    %r = binary add i64 %past, %three
    return i64 %r
}

function @several(%from : ptr) -> i64 [no_inline=yes] {
  slot $first : obj<264x8>
  slot $word : i64
  slot $second : obj<1160x8>
  slot $third : obj<1000x8>
  block ^entry:
    store volatile i64 3, $word
    %first = addr $first
    %second = addr $second
    %third = addr $third
    copyobj 264x8 %from, %first
    copyobj 1160x8 %from, %second
    copyobj 1000x8 %from, %third
    %a = call i64 @past_sixteen(%first)
    %b = call i64 @past_sixteen(%second)
    %c = call i64 @past_sixteen(%third)
    %d = call i64 @past_sixteen(%first)
    %w = load volatile i64 $word
    %three = binary sub i64 %w, 3
    %ab = binary add i64 %a, %b
    %cd = binary add i64 %c, %d
    %all = binary add i64 %ab, %cd
    %r = binary add i64 %all, %three
    return i64 %r
}

function @main() -> i32 [role=entry] {
  slot $from : obj<1160x8>
  block ^entry:
    %from = addr $from
    zeroinit 1160x8 %from
    store i64 2, %from
    %a = call i64 @one(%from)
    %b = call i64 @several(%from)
    %sum = load i64 @sum
    %ten = binary sub i64 %sum, 10
    %ab = binary add i64 %a, %b
    %r = binary add i64 %ab, %ten
    %code = convert trunc i32 i64 %r
    return i32 %code
}
