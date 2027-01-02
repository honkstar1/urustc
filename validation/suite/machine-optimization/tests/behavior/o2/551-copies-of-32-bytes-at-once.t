# A function with `avx2` can move 32 bytes at once. What is left at the end takes
# smaller steps, and no byte past the object may change. `plain` has no AVX2: its
# caller clears the upper halves of the registers before the call, and the value
# that is live over it is still right.
function @plain(%x : f64) -> f64 [no_inline=yes] {
  block ^entry:
    %y = binary mul f64 %x, 1.5
    return f64 %y
}
function @copy_32(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 32x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_32(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 32x1 %to
    return void
}
function @copy_40(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 40x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_40(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 40x1 %to
    return void
}
function @copy_47(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 47x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_47(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 47x1 %to
    return void
}
function @copy_63(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 63x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_63(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 63x1 %to
    return void
}
function @copy_80(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 80x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_80(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 80x1 %to
    return void
}
function @copy_100(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 100x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_100(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 100x1 %to
    return void
}
function @copy_127(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 127x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_127(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 127x1 %to
    return void
}
function @copy_200(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 200x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_200(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 200x1 %to
    return void
}
function @copy_256(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 256x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_256(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 256x1 %to
    return void
}
function @copy_496(%to : ptr, %from : ptr) -> f64 [avx2=yes, no_inline=yes] {
  block ^entry:
    copyobj 496x1 %from, %to
    %a = call f64 @plain(2.0)
    %b = call f64 @plain(%a)
    %c = binary add f64 %a, %b
    return f64 %c
}
function @clear_496(%to : ptr) -> void [avx2=yes, no_inline=yes] {
  block ^entry:
    zeroinit 496x1 %to
    return void
}
# How many of the 512 bytes at `p` are not the number that they should be: their
# place, moved by `by`, below `n`, and 238 from there on.
function @wrong(%p : ptr, %n : i64, %by : i64, %mask : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^each
  block ^each:
    %i = phi i64 [^entry: 0, ^next: %i1]
    %count = phi i64 [^entry: 0, ^next: %count1]
    %at = index u8 %p, %i
    %b = load u8 %at
    %is = convert zext i64 u8 %b
    %inside = cmp ult i64 %i, %n
    branch %inside, ^in, ^out
  block ^in:
    %sum = binary add i64 %i, %by
    %want = binary and i64 %sum, %mask
    %bad_in = cmp ne i64 %is, %want
    jump ^next
  block ^out:
    %bad_out = cmp ne i64 %is, 238
    jump ^next
  block ^next:
    %bad = phi i64 [^in: %bad_in, ^out: %bad_out]
    %count1 = binary add i64 %count, %bad
    %i1 = binary add i64 %i, 1
    %more = cmp ult i64 %i1, 512
    branch %more, ^each, ^done
  block ^done:
    return i64 %count1
}
function @fill(%p : ptr, %by : i64, %mask : i64, %or : i64) -> void [no_inline=yes] {
  block ^entry:
    jump ^each
  block ^each:
    %i = phi i64 [^entry: 0, ^each: %i1]
    %at = index u8 %p, %i
    %sum = binary add i64 %i, %by
    %low = binary and i64 %sum, %mask
    %all = binary or i64 %low, %or
    %b = convert trunc u8 i64 %all
    store u8 %b, %at
    %i1 = binary add i64 %i, 1
    %more = cmp ult i64 %i1, 512
    branch %more, ^each, ^done
  block ^done:
    return void
}
function @main() -> i64 {
  slot $from : obj<512x16>
  slot $to : obj<512x16>
  block ^entry:
    %from = addr $from
    %to = addr $to
    call void @fill(%from, 3, 255, 0)
    call void @fill(%to, 0, 0, 238)
    %f32 = call f64 @copy_32(%to, %from)
    %g32 = cmp ne f64 %f32, 7.5
    %c32 = call i64 @wrong(%to, 32, 3, 255)
    call void @clear_32(%to)
    %z32 = call i64 @wrong(%to, 32, 0, 0)
    %s32 = binary or i64 %c32, %z32
    %u32 = binary or i64 %s32, %g32
    %t32 = binary or i64 0, %u32
    call void @fill(%to, 0, 0, 238)
    %f40 = call f64 @copy_40(%to, %from)
    %g40 = cmp ne f64 %f40, 7.5
    %c40 = call i64 @wrong(%to, 40, 3, 255)
    call void @clear_40(%to)
    %z40 = call i64 @wrong(%to, 40, 0, 0)
    %s40 = binary or i64 %c40, %z40
    %u40 = binary or i64 %s40, %g40
    %t40 = binary or i64 %t32, %u40
    call void @fill(%to, 0, 0, 238)
    %f47 = call f64 @copy_47(%to, %from)
    %g47 = cmp ne f64 %f47, 7.5
    %c47 = call i64 @wrong(%to, 47, 3, 255)
    call void @clear_47(%to)
    %z47 = call i64 @wrong(%to, 47, 0, 0)
    %s47 = binary or i64 %c47, %z47
    %u47 = binary or i64 %s47, %g47
    %t47 = binary or i64 %t40, %u47
    call void @fill(%to, 0, 0, 238)
    %f63 = call f64 @copy_63(%to, %from)
    %g63 = cmp ne f64 %f63, 7.5
    %c63 = call i64 @wrong(%to, 63, 3, 255)
    call void @clear_63(%to)
    %z63 = call i64 @wrong(%to, 63, 0, 0)
    %s63 = binary or i64 %c63, %z63
    %u63 = binary or i64 %s63, %g63
    %t63 = binary or i64 %t47, %u63
    call void @fill(%to, 0, 0, 238)
    %f80 = call f64 @copy_80(%to, %from)
    %g80 = cmp ne f64 %f80, 7.5
    %c80 = call i64 @wrong(%to, 80, 3, 255)
    call void @clear_80(%to)
    %z80 = call i64 @wrong(%to, 80, 0, 0)
    %s80 = binary or i64 %c80, %z80
    %u80 = binary or i64 %s80, %g80
    %t80 = binary or i64 %t63, %u80
    call void @fill(%to, 0, 0, 238)
    %f100 = call f64 @copy_100(%to, %from)
    %g100 = cmp ne f64 %f100, 7.5
    %c100 = call i64 @wrong(%to, 100, 3, 255)
    call void @clear_100(%to)
    %z100 = call i64 @wrong(%to, 100, 0, 0)
    %s100 = binary or i64 %c100, %z100
    %u100 = binary or i64 %s100, %g100
    %t100 = binary or i64 %t80, %u100
    call void @fill(%to, 0, 0, 238)
    %f127 = call f64 @copy_127(%to, %from)
    %g127 = cmp ne f64 %f127, 7.5
    %c127 = call i64 @wrong(%to, 127, 3, 255)
    call void @clear_127(%to)
    %z127 = call i64 @wrong(%to, 127, 0, 0)
    %s127 = binary or i64 %c127, %z127
    %u127 = binary or i64 %s127, %g127
    %t127 = binary or i64 %t100, %u127
    call void @fill(%to, 0, 0, 238)
    %f200 = call f64 @copy_200(%to, %from)
    %g200 = cmp ne f64 %f200, 7.5
    %c200 = call i64 @wrong(%to, 200, 3, 255)
    call void @clear_200(%to)
    %z200 = call i64 @wrong(%to, 200, 0, 0)
    %s200 = binary or i64 %c200, %z200
    %u200 = binary or i64 %s200, %g200
    %t200 = binary or i64 %t127, %u200
    call void @fill(%to, 0, 0, 238)
    %f256 = call f64 @copy_256(%to, %from)
    %g256 = cmp ne f64 %f256, 7.5
    %c256 = call i64 @wrong(%to, 256, 3, 255)
    call void @clear_256(%to)
    %z256 = call i64 @wrong(%to, 256, 0, 0)
    %s256 = binary or i64 %c256, %z256
    %u256 = binary or i64 %s256, %g256
    %t256 = binary or i64 %t200, %u256
    call void @fill(%to, 0, 0, 238)
    %f496 = call f64 @copy_496(%to, %from)
    %g496 = cmp ne f64 %f496, 7.5
    %c496 = call i64 @wrong(%to, 496, 3, 255)
    call void @clear_496(%to)
    %z496 = call i64 @wrong(%to, 496, 0, 0)
    %s496 = binary or i64 %c496, %z496
    %u496 = binary or i64 %s496, %g496
    %t496 = binary or i64 %t256, %u496
    %bad = cmp ne i64 %t496, 0
    return i64 %bad
}
