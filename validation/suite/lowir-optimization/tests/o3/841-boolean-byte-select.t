# The signed copy is a different view of the same zero or one.
function @either(%x : i32) -> u8 [no_inline=yes] {
  block ^entry:
    %offset = binary sub i32 %x, 1
    %pair = cmp ule i32 %offset, 1
    %a = convert trunc u8 i64 %pair
    %cond = copy i8 %a
    %third = cmp eq i32 %x, 3
    %b = convert trunc u8 i64 %third
    %result = select u8 %cond, %a, %b
    return u8 %result
}

# A nonzero byte can have its low bit clear.
function @raw(%x : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %cond = copy i8 %x
    %result = select u8 %cond, %x, 1
    return u8 %result
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %even = call u8 @raw(2)
    %kept = cmp eq u8 %even, 2
    branch %kept, ^loop, ^fail
  block ^loop:
    %x = phi i32 [^entry: -128, ^step: %next]
    %got = call u8 @either(%x)
    %offset = binary sub i32 %x, 1
    %hit = cmp ult i32 %offset, 3
    %want = convert trunc u8 i64 %hit
    %ok = cmp eq u8 %got, %want
    branch %ok, ^step, ^fail
  block ^step:
    %next = binary add i32 %x, 1
    %more = cmp lt i32 %next, 128
    branch %more, ^loop, ^pass
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
