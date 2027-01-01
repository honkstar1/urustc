function @scatter(%out : ptr, %from : ptr, %a : f32, %b : f32) -> void [linkage=c, binding=strong] {
  slot $ray : obj<20x4>
  slot $some : obj<24x4>
  block ^entry:
    %ray = addr $ray
    copyobj 12x4 %from, %ray
    %x = index i8 %ray, 12
    store f32 %a, %x
    %y = index i8 %ray, 16
    store f32 %b, %y
    %up = cmp gt f32 %a, 0f
    branch %up, ^kept, ^lost
  block ^kept:
    store u32 1, $some
    %some = addr $some
    %payload = index i8 %some, 4
    copyobj 20x4 $ray, %payload
    jump ^done
  block ^lost:
    store u32 0, $some
    jump ^done
  block ^done:
    copyobj 24x4 $some, %out
    return void
}
function @volatile_end(%out : ptr, %from : ptr, %a : f32) -> void [linkage=c, binding=strong] {
  slot $ray : obj<20x4>
  slot $some : obj<24x4>
  block ^entry:
    %ray = addr $ray
    copyobj 16x4 %from, %ray
    %y = index i8 %ray, 16
    store volatile f32 %a, %y
    %some = addr $some
    store u32 1, %some
    %payload = index i8 %some, 4
    copyobj 20x4 $ray, %payload
    copyobj 24x4 $some, %out
    return void
}
function @check(%o : ptr, %tag : u32, %first : u32, %a : f32, %b : f32) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %t = load u32 %o
    %p1 = index i8 %o, 4
    %w = load u32 %p1
    %p3 = index i8 %o, 12
    %w3 = load u32 %p3
    %p4 = index i8 %o, 16
    %x = load f32 %p4
    %p5 = index i8 %o, 20
    %y = load f32 %p5
    %c0 = cmp eq u32 %t, %tag
    %c1 = cmp eq u32 %w, %first
    %third = binary add u32 %first, 2
    %c3 = cmp eq u32 %w3, %third
    %c4 = cmp eq f32 %x, %a
    %c5 = cmp eq f32 %y, %b
    %r0 = select i64 %c0, 1, 0
    %r1 = select i64 %c1, %r0, 0
    %r3 = select i64 %c3, %r1, 0
    %r4 = select i64 %c4, %r3, 0
    %r5 = select i64 %c5, %r4, 0
    return i64 %r5
}
function @main() -> i32 [linkage=c, binding=strong] {
  slot $from : obj<16x4>
  slot $out : obj<24x4>
  block ^entry:
    %from = addr $from
    store u32 41, %from
    %f1 = index i8 %from, 4
    store u32 42, %f1
    %f2 = index i8 %from, 8
    store u32 43, %f2
    %f3 = index i8 %from, 12
    store f32 6.5f, %f3
    %out = addr $out
    call void @scatter(%out, %from, 2.5f, 3.5f)
    %one = call i64 @check(%out, 1, 41, 2.5f, 3.5f)
    call void @scatter(%out, %from, -1f, 3.5f)
    %tag = load u32 %out
    %none = cmp eq u32 %tag, 0
    call void @volatile_end(%out, %from, 4.5f)
    %two = call i64 @check(%out, 1, 41, 6.5f, 4.5f)
    %all = select i64 %none, %one, 0
    %both = binary and i64 %all, %two
    %bad = binary xor i64 %both, 1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
