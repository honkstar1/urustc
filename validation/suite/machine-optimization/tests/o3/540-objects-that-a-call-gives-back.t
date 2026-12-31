# A call that keeps no pointer into an object gives its place back. So three
# objects that are each made for one call need one place, and a result that is
# the next call's argument needs a second one beside it.

function @use(%from : ptr [alias=exclusive, object_bytes=4096, unkept=yes]) -> i64 [no_inline=yes] {
  block ^entry:
    %a = load i64 %from
    %at = index i64 %from, 511
    %b = load i64 %at
    store i64 0, %from
    store i64 0, %at
    %r = binary sub i64 %a, %b
    return i64 %r
}

# The same for an object at a multiple of 64.
function @use_aligned(%from : ptr [alias=exclusive, object_bytes=4096, unkept=yes]) -> i64 [no_inline=yes] {
  block ^entry:
    %at = copy i64 %from
    %off = binary and i64 %at, 63
    %a = load i64 %from
    %last = index i64 %from, 511
    %b = load i64 %last
    store i64 0, %from
    %r = binary sub i64 %a, %b
    %s = binary add i64 %r, %off
    return i64 %s
}

# It writes the result while it still reads the argument.
function @turned(%ret : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=4096, unkept=yes],
                 %from : ptr [alias=exclusive, object_bytes=4096, unkept=yes]) -> void [no_inline=yes] {
  block ^entry:
    jump ^next
  block ^next:
    %i = phi i64 [^entry: 0, ^next: %n]
    %p = index i64 %from, %i
    %v = load i64 %p
    %j = binary sub i64 511, %i
    %q = index i64 %ret, %j
    store i64 %v, %q
    %n = binary add i64 %i, 1
    %more = cmp ult i64 %n, 512
    branch %more, ^next, ^done
  block ^done:
    return void
}

# It can keep the address.
function @kept(%from : ptr [alias=exclusive, object_bytes=4096]) -> ptr [no_inline=yes] {
  block ^entry:
    return ptr %from
}

function @one_after_another(%x : ptr, %y : ptr, %z : ptr) -> i64 [no_inline=yes] {
  slot $a : obj<4096x8>
  slot $b : obj<4096x8>
  slot $c : obj<4096x8>
  block ^entry:
    %pa = addr $a
    copyobj 4096x8 %x, %pa
    %ra = call i64 @use(%pa)
    %pb = addr $b
    copyobj 4096x8 %y, %pb
    %rb = call i64 @use(%pb)
    %pc = addr $c
    copyobj 4096x8 %z, %pc
    %rc = call i64 @use(%pc)
    %s = binary add i64 %ra, %rb
    %t = binary add i64 %s, %rc
    return i64 %t
}

function @result_to_argument(%x : ptr) -> i64 [no_inline=yes] {
  slot $a : obj<4096x8>
  slot $b : obj<4096x8>
  slot $c : obj<4096x8>
  slot $d : obj<4096x8>
  block ^entry:
    %pa = addr $a
    copyobj 4096x8 %x, %pa
    %pb = addr $b
    call void @turned(%pb, %pa)
    %rb = load i64 %pb
    %pc = addr $c
    call void @turned(%pc, %pb)
    %pd = addr $d
    call void @turned(%pd, %pc)
    %rd = call i64 @use(%pd)
    %r = binary xor i64 %rb, %rd
    return i64 %r
}

# The objects have an alignment that the frame does not have by itself.
function @aligned(%x : ptr, %y : ptr) -> i64 [no_inline=yes] {
  slot $a : obj<4096x64>
  slot $n : obj<256x8>
  slot $b : obj<4096x64>
  block ^entry:
    %pa = addr $a
    copyobj 4096x8 %x, %pa
    %ra = call i64 @use_aligned(%pa)
    %pn = addr $n
    copyobj 256x8 %x, %pn
    %pb = addr $b
    copyobj 4096x8 %y, %pb
    %rb = call i64 @use_aligned(%pb)
    %rn = load i64 %pn
    %s = binary add i64 %ra, %rb
    %t = binary add i64 %s, %rn
    return i64 %t
}

# The first object is read again through the address that came back.
function @not_given_back(%x : ptr, %y : ptr) -> i64 [no_inline=yes] {
  slot $a : obj<4096x8>
  slot $b : obj<4096x8>
  block ^entry:
    %pa = addr $a
    copyobj 4096x8 %x, %pa
    %still = call ptr @kept(%pa)
    %pb = addr $b
    copyobj 4096x8 %y, %pb
    %rb = call i64 @use(%pb)
    %ra = load i64 %still
    %s = binary add i64 %ra, %rb
    return i64 %s
}

global @first : obj<4096x8> = {
  zero 4096
}
global @second : obj<4096x8> = {
  zero 4096
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %x = addr @first
    %y = addr @second
    jump ^fill
  block ^fill:
    %i = phi i64 [^entry: 0, ^fill: %n]
    %v = binary mul i64 %i, %i
    %p = index i64 %x, %i
    store i64 %v, %p
    %w = binary add i64 %v, 3
    %d = binary mul i64 %w, 2
    %q = index i64 %y, %i
    store i64 %d, %q
    %n = binary add i64 %i, 1
    %more = cmp ult i64 %n, 512
    branch %more, ^fill, ^ask
  block ^ask:
    %one = call i64 @one_after_another(%x, %y, %x)
    %ok1 = cmp eq i64 %one, -1044484
    %two = call i64 @result_to_argument(%x)
    %ok2 = cmp eq i64 %two, 0
    %three = call i64 @aligned(%x, %y)
    %ok3 = cmp eq i64 %three, -783363
    %four = call i64 @not_given_back(%y, %x)
    %ok4 = cmp eq i64 %four, -261115
    %e = binary and i1 %ok1, %ok2
    %f = binary and i1 %e, %ok3
    %g = binary and i1 %f, %ok4
    %z = convert zext i32 i1 %g
    %r = binary sub i32 1, %z
    return i32 %r
}
