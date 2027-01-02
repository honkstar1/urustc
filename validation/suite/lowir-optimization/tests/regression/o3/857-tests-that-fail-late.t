# A loop over arrays tests each index, and the first test that fails ends it.
# All tests in @blend and @moved compare a number that goes up by one with a
# limit that stays, or ask the same in each round. So it is known before the
# loop how many rounds pass all of them, and those rounds can run in lanes.
# The loop goes on from there: it still fails in the round and with the index
# that it failed with before, after the same stores. In @running each round
# reads what the one before has stored. It has no lanes, and needs no copy.
function @blend(%out : ptr, %outs : i64, %in : ptr, %ins : i64, %factor : ptr, %factors : i64, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %more = cmp ult i64 %i, %n
    branch %more, ^first, ^done

  block ^first:
    %known = cmp ult i64 %i, %ins
    branch %known, ^second, ^failed

  block ^second:
    %from = index f32 %in, %i
    %x = load f32 %from
    %some = cmp ne i64 %factors, 0
    branch %some, ^third, ^failed

  block ^third:
    %f = load f32 %factor
    %y = binary mul f32 %x, %f
    %room = cmp ult i64 %i, %outs
    branch %room, ^next, ^failed

  block ^next:
    %to = index f32 %out, %i
    %old = load f32 %to
    %new = binary add f32 %old, %y
    store f32 %new, %to
    %up = binary add i64 %i, 1
    jump ^loop

  block ^failed:
    %how = binary sub i64 -1, %i
    return i64 %how

  block ^done:
    return i64 %n
}

function @moved(%out : ptr, %outs : i64, %in : ptr, %ins : i64, %by : i64, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %more = cmp ult i64 %i, %n
    branch %more, ^first, ^done

  block ^first:
    %far = binary add i64 %i, %by
    %known = cmp ult i64 %far, %ins
    branch %known, ^second, ^failed

  block ^second:
    %from = index i32 %in, %far
    %x = load i32 %from
    %room = cmp ult i64 %i, %outs
    branch %room, ^next, ^failed

  block ^next:
    %to = index i32 %out, %i
    %twice = binary add i32 %x, %x
    store i32 %twice, %to
    %up = binary add i64 %i, 1
    jump ^loop

  block ^failed:
    %how = binary sub i64 -1, %i
    return i64 %how

  block ^done:
    return i64 %n
}

function @running(%out : ptr, %outs : i64, %in : ptr, %ins : i64, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %more = cmp ult i64 %i, %n
    branch %more, ^first, ^done

  block ^first:
    %known = cmp ult i64 %i, %ins
    branch %known, ^second, ^failed

  block ^second:
    %from = index i32 %in, %i
    %x = load i32 %from
    %up = binary add i64 %i, 1
    %room = cmp ult i64 %up, %outs
    branch %room, ^next, ^failed

  block ^next:
    %last = index i32 %out, %i
    %sum = load i32 %last
    %next = binary add i32 %sum, %x
    %to = index i32 %out, %up
    store i32 %next, %to
    jump ^loop

  block ^failed:
    %how = binary sub i64 -1, %i
    return i64 %how

  block ^done:
    return i64 %n
}

# Whether @blend returns %want and has changed the first %rounds of 48 numbers.
function @blends(%outs : i64, %ins : i64, %factors : i64, %n : i64, %want : i64, %rounds : i64) -> i64 [no_inline=yes] {
  slot $out : obj<256x16>
  slot $in : obj<256x16>
  slot $factor : f32

  block ^entry:
    %out = addr $out
    %in = addr $in
    %factor = addr $factor
    store f32 0.5, %factor
    jump ^fill

  block ^fill:
    %k = phi i64 [^entry: 0, ^fill: %k1]
    %a = index f32 %out, %k
    store volatile f32 1.0, %a
    %b = index f32 %in, %k
    store volatile f32 2.0, %b
    %k1 = binary add i64 %k, 1
    %filling = cmp ult i64 %k1, 48
    branch %filling, ^fill, ^run

  block ^run:
    %got = call i64 @blend(%out, %outs, %in, %ins, %factor, %factors, %n)
    %right = cmp eq i64 %got, %want
    jump ^check

  block ^check:
    %c = phi i64 [^run: 0, ^check: %c1]
    %good = phi i64 [^run: %right, ^check: %good1]
    %at = index f32 %out, %c
    %now = load volatile f32 %at
    %changed = cmp ult i64 %c, %rounds
    %due = select f32 %changed, 2.0, 1.0
    %same = cmp eq f32 %now, %due
    %good1 = binary and i64 %good, %same
    %c1 = binary add i64 %c, 1
    %checking = cmp ult i64 %c1, 48
    branch %checking, ^check, ^out

  block ^out:
    return i64 %good1
}

# The same for @moved, whose array holds 0, 1, 2 and so on.
function @moves(%outs : i64, %ins : i64, %by : i64, %n : i64, %want : i64, %rounds : i64) -> i64 [no_inline=yes] {
  slot $out : obj<256x16>
  slot $in : obj<256x16>

  block ^entry:
    %out = addr $out
    %in = addr $in
    jump ^fill

  block ^fill:
    %k = phi i64 [^entry: 0, ^fill: %k1]
    %a = index i32 %out, %k
    store volatile i32 -1, %a
    %b = index i32 %in, %k
    %number = convert trunc i32 i64 %k
    store volatile i32 %number, %b
    %k1 = binary add i64 %k, 1
    %filling = cmp ult i64 %k1, 48
    branch %filling, ^fill, ^run

  block ^run:
    %got = call i64 @moved(%out, %outs, %in, %ins, %by, %n)
    %right = cmp eq i64 %got, %want
    jump ^check

  block ^check:
    %c = phi i64 [^run: 0, ^check: %c1]
    %good = phi i64 [^run: %right, ^check: %good1]
    %at = index i32 %out, %c
    %now = load volatile i32 %at
    %changed = cmp ult i64 %c, %rounds
    %far = binary add i64 %c, %by
    %twice = binary mul i64 %far, 2
    %number1 = convert trunc i32 i64 %twice
    %due = select i32 %changed, %number1, -1
    %same = cmp eq i32 %now, %due
    %good1 = binary and i64 %good, %same
    %c1 = binary add i64 %c, 1
    %checking = cmp ult i64 %c1, 48
    branch %checking, ^check, ^out

  block ^out:
    return i64 %good1
}

function @sums() -> i64 [no_inline=yes] {
  slot $out : obj<96x16>
  slot $in : obj<96x16>

  block ^entry:
    %out = addr $out
    %in = addr $in
    jump ^fill

  block ^fill:
    %k = phi i64 [^entry: 0, ^fill: %k1]
    %a = index i32 %out, %k
    store volatile i32 1, %a
    %b = index i32 %in, %k
    store volatile i32 3, %b
    %k1 = binary add i64 %k, 1
    %filling = cmp ult i64 %k1, 24
    branch %filling, ^fill, ^run

  block ^run:
    %got = call i64 @running(%out, 21, %in, 24, 24)
    %right = cmp eq i64 %got, -21
    %at = index i32 %out, 20
    %last = load volatile i32 %at
    %sum = cmp eq i32 %last, 61
    %at1 = index i32 %out, 21
    %next = load volatile i32 %at1
    %kept = cmp eq i32 %next, 1
    %both = binary and i64 %right, %sum
    %all = binary and i64 %both, %kept
    return i64 %all
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %b0 = call i64 @blends(48, 48, 1, 48, 48, 48)
    %b1 = call i64 @blends(48, 31, 1, 48, -32, 31)
    %b2 = call i64 @blends(23, 48, 1, 48, -24, 23)
    %b3 = call i64 @blends(48, 48, 0, 48, -1, 0)
    %b4 = call i64 @blends(3, 48, 1, 48, -4, 3)
    %b5 = call i64 @blends(48, 48, 1, 0, 0, 0)
    %m0 = call i64 @moves(48, 48, 5, 43, 43, 43)
    %m1 = call i64 @moves(48, 48, 1, 48, -48, 47)
    %m2 = call i64 @moves(17, 48, 0, 48, -18, 17)
    # The index begins at the greatest number, and the next one is 0.
    %m3 = call i64 @moves(48, 48, -1, 48, -1, 0)
    %r = call i64 @sums()
    %a0 = binary and i64 %b0, %b1
    %a1 = binary and i64 %a0, %b2
    %a2 = binary and i64 %a1, %b3
    %a3 = binary and i64 %a2, %b4
    %a4 = binary and i64 %a3, %b5
    %a5 = binary and i64 %a4, %m0
    %a6 = binary and i64 %a5, %m1
    %a7 = binary and i64 %a6, %m2
    %a8 = binary and i64 %a7, %m3
    %a9 = binary and i64 %a8, %r
    %ok = convert trunc i32 i64 %a9
    %status = select i32 %ok, 42, 1
    return i32 %status
}
