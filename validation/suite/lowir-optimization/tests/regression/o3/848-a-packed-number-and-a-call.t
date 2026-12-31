# A result in one word has its tag in the low half and its number in the high
# half. One path packs the two, on the other a call returns them, and then the
# number is read. Cut it out behind the call, and the first path has nothing to
# pack or to unpack (@number, and with both halves @both). Leave the word alone
# if it is read as a whole too (@whole) or if both paths call (@calls).
function @slow(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %y = binary mul i64 %x, 4294967297
    return i64 %y
}

function @number(%table : ptr, %x : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %n = load u32 %table
    %known = cmp ult u32 %n, 2147483648
    branch %known, ^fast, ^ask
  block ^fast:
    %w = convert zext i64 u32 %n
    %up = binary shl i64 %w, 32
    %packed = binary or i64 %up, 4
    jump ^join
  block ^ask:
    %answer = call i64 @slow(%x)
    %tag = convert trunc u8 i64 %answer
    %good = cmp eq u8 %tag, 4
    branch %good, ^join, ^bad
  block ^join:
    %r = phi i64 [^fast: %packed, ^ask: %answer]
    %high = binary ushr i64 %r, 32
    %found = convert trunc i32 i64 %high
    return i32 %found
  block ^bad:
    return i32 -1
}

function @both(%table : ptr, %x : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %n = load u32 %table
    %known = cmp ult u32 %n, 2147483648
    branch %known, ^fast, ^ask
  block ^fast:
    %w = convert zext i64 u32 %n
    %up = binary shl i64 %w, 32
    %packed = binary or i64 %up, 4
    jump ^join
  block ^ask:
    %answer = call i64 @slow(%x)
    jump ^join
  block ^join:
    %r = phi i64 [^fast: %packed, ^ask: %answer]
    %high = binary ushr i64 %r, 32
    %found = convert trunc i32 i64 %high
    %tag = convert trunc u8 i64 %r
    %good = cmp eq u8 %tag, 4
    branch %good, ^yes, ^no
  block ^yes:
    return i32 %found
  block ^no:
    return i32 -1
}

function @whole(%table : ptr, %x : i64, %out : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %n = load u32 %table
    %known = cmp ult u32 %n, 2147483648
    branch %known, ^fast, ^ask
  block ^fast:
    %w = convert zext i64 u32 %n
    %up = binary shl i64 %w, 32
    %packed = binary or i64 %up, 4
    jump ^join
  block ^ask:
    %answer = call i64 @slow(%x)
    jump ^join
  block ^join:
    %r = phi i64 [^fast: %packed, ^ask: %answer]
    store i64 %r, %out
    %high = binary ushr i64 %r, 32
    %found = convert trunc i32 i64 %high
    return i32 %found
}

function @calls(%x : i64, %first : i1) -> i32 [no_inline=yes] {
  block ^entry:
    branch %first, ^one, ^two
  block ^one:
    %a = call i64 @slow(%x)
    jump ^join
  block ^two:
    %y = binary add i64 %x, 9
    %b = call i64 @slow(%y)
    jump ^join
  block ^join:
    %r = phi i64 [^one: %a, ^two: %b]
    %high = binary ushr i64 %r, 32
    %found = convert trunc i32 i64 %high
    return i32 %found
}
