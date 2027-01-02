# A wide loop over short numbers takes one register a round, and its round is
# little work. So several rounds can share one test. But each round waits for the
# sum of the one before, and copies of the round would still wait for each other.
# These additions have any order, so that the new registers are added to each
# other first. The sum then waits for one addition in each turn. The limit of a
# wide loop is a number that the counter can still have when a round begins.
# @far counts up to the greatest number of its type.
function @sum(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %s = phi u16 [^entry: 7, ^next: %s1]
    %more = cmp ult i64 %i, %n
    branch %more, ^next, ^out

  block ^next:
    %at = index u16 %p, %i
    %x = load u16 %at
    %s1 = binary add u16 %s, %x
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    %wide = convert zext i64 u16 %s
    return i64 %wide
}

function @any(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %s = phi u8 [^entry: 0, ^next: %s1]
    %more = cmp ult i64 %i, %n
    branch %more, ^next, ^out

  block ^next:
    %at = index u8 %p, %i
    %x = load u8 %at
    %s1 = binary or u8 %s, %x
    %up = binary add i64 %i, 1
    jump ^loop

  block ^out:
    %wide = convert zext i64 u8 %s
    return i64 %wide
}

function @far(%p : ptr, %from : u32, %to : u32) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi u32 [^entry: %from, ^next: %up]
    %q = phi ptr [^entry: %p, ^next: %q1]
    %s = phi u8 [^entry: 0, ^next: %s1]
    %more = cmp ult u32 %i, %to
    branch %more, ^next, ^out

  block ^next:
    %x = load u8 %q
    %s1 = binary xor u8 %s, %x
    %q1 = index u8 %q, 1
    %up = binary add u32 %i, 1
    jump ^loop

  block ^out:
    %wide = convert zext i64 u8 %s
    return i64 %wide
}

# The three results for the first %n numbers, as a loop without lanes has them.
function @right(%w : ptr, %b : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %up]
    %s = phi u16 [^entry: 7, ^next: %s1]
    %o = phi u8 [^entry: 0, ^next: %o1]
    %d = phi u8 [^entry: 0, ^next: %d1]
    %more = cmp ult i64 %i, %n
    branch %more, ^next, ^ask

  block ^next:
    %at = index u16 %w, %i
    %x = load volatile u16 %at
    %s1 = binary add u16 %s, %x
    %to = index u8 %b, %i
    %y = load volatile u8 %to
    %o1 = binary or u8 %o, %y
    %d1 = binary xor u8 %d, %y
    %up = binary add i64 %i, 1
    jump ^loop

  block ^ask:
    %s2 = convert zext i64 u16 %s
    %s3 = call i64 @sum(%w, %n)
    %s4 = cmp eq i64 %s2, %s3
    %o2 = convert zext i64 u8 %o
    %o3 = call i64 @any(%b, %n)
    %o4 = cmp eq i64 %o2, %o3
    %first = binary sub i64 4294967295, %n
    %from = convert trunc u32 i64 %first
    %d2 = convert zext i64 u8 %d
    %d3 = call i64 @far(%b, %from, 4294967295)
    %d4 = cmp eq i64 %d2, %d3
    %a = binary and i64 %s4, %o4
    %all = binary and i64 %a, %d4
    return i64 %all
}

function @main() -> i32 [role=entry] {
  slot $w : obj<512x16>
  slot $b : obj<256x16>

  block ^entry:
    %w = addr $w
    %b = addr $b
    jump ^fill

  block ^fill:
    %k = phi i64 [^entry: 0, ^fill: %k1]
    %odd = binary mul i64 %k, 40503
    %x = convert trunc u16 i64 %odd
    %at = index u16 %w, %k
    store volatile u16 %x, %at
    # One more bit of the byte is set as the array goes on.
    %bit = binary ushr i64 %k, 5
    %one = binary shl i64 1, %bit
    %y = convert trunc u8 i64 %one
    %to = index u8 %b, %k
    store volatile u8 %y, %to
    %k1 = binary add i64 %k, 1
    %filling = cmp ult i64 %k1, 256
    branch %filling, ^fill, ^each

  block ^each:
    %n = phi i64 [^fill: 0, ^each: %n1]
    %good = phi i64 [^fill: 1, ^each: %good1]
    %one1 = call i64 @right(%w, %b, %n)
    %good1 = binary and i64 %good, %one1
    %n1 = binary add i64 %n, 1
    %more = cmp ule i64 %n1, 256
    branch %more, ^each, ^out

  block ^out:
    %ok = convert trunc i32 i64 %good1
    %status = select i32 %ok, 42, 1
    return i32 %status
}
