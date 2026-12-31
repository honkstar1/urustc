# A copy as large as a register is a load and a store, which a later load can
# see through. One of up to 128 bytes is a row of moves.
declare function @memcpy(%dst : ptr, %src : ptr, %n : i64) -> ptr [unwind=no, linkage=c]
declare function @memset(%dst : ptr, %ch : i32, %n : i64) -> ptr [unwind=no, linkage=c]

function @word(%dst : ptr, %src : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call ptr @memcpy(%dst, %src, 8)
    %v = load i64 %dst
    return i64 %v
}
function @half(%dst : ptr, %src : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %r = call ptr @memcpy(%dst, %src, 4)
    %v = load u32 %r
    return u32 %v
}
function @copy_128(%dst : ptr, %src : ptr) -> ptr [no_inline=yes] {
  block ^entry:
    %r = call ptr @memcpy(%dst, %src, 128)
    return ptr %r
}
function @clear_120(%dst : ptr) -> void [no_inline=yes] {
  block ^entry:
    %r = call ptr @memset(%dst, 0, 120)
    return void
}
# The library can do better with more.
function @copy_129(%dst : ptr, %src : ptr) -> ptr [no_inline=yes] {
  block ^entry:
    %r = call ptr @memcpy(%dst, %src, 129)
    return ptr %r
}
function @main() -> i32 {
  slot $from : obj<272x8>
  slot $to : obj<272x8>
  block ^entry:
    %from = addr $from
    %to = addr $to
    jump ^fill
  block ^fill:
    %i = phi i64 [^entry: 0, ^fill: %next]
    %p = index u8 %from, %i
    %b = convert trunc u8 i64 %i
    store u8 %b, %p
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 272
    branch %more, ^fill, ^test
  block ^test:
    %w = call i64 @word(%to, %from)
    %w_bad = cmp ne i64 %w, 506097522914230528
    %past = index u8 %from, 8
    %h = call u32 @half(%to, %past)
    %h_bad = cmp ne u32 %h, 185207048
    %c = call ptr @copy_128(%to, %from)
    %last = index u8 %c, 127
    %l = load u8 %last
    %l_bad = cmp ne u8 %l, 127
    call void @clear_120(%to)
    %in = index u8 %to, 119
    %z = load u8 %in
    %z_bad = cmp ne u8 %z, 0
    %out = index u8 %to, 120
    %k = load u8 %out
    %k_bad = cmp ne u8 %k, 120
    %d = call ptr @copy_129(%to, %past)
    %end = index u8 %d, 128
    %e = load u8 %end
    %e_bad = cmp ne u8 %e, 136
    %b0 = binary or i64 %w_bad, %h_bad
    %b1 = binary or i64 %l_bad, %z_bad
    %b2 = binary or i64 %k_bad, %e_bad
    %b3 = binary or i64 %b0, %b1
    %b4 = binary or i64 %b3, %b2
    %wrong = convert trunc i32 i64 %b4
    return i32 %wrong
}
