# Each short-circuit result is stored as a bit and read as a byte.
function @inside(%x : i32) -> i32 [no_inline=yes] {
  slot $pair : i1
  slot $three : i1
  block ^entry:
    %one = cmp eq i32 %x, 1
    store i1 %one, $pair
    %a = load i8 $pair
    branch %a, ^next, ^second
  block ^second:
    %two = cmp eq i32 %x, 2
    store i1 %two, $pair
    jump ^next
  block ^next:
    %b = load i8 $pair
    store i1 %b, $three
    %c = load i8 $three
    branch %c, ^done, ^third
  block ^third:
    %three = cmp eq i32 %x, 3
    store i1 %three, $three
    jump ^done
  block ^done:
    %d = load i8 $three
    branch %d, ^yes, ^no
  block ^yes:
    return i32 7
  block ^no:
    return i32 11
}

# A byte store can write all eight bits, even into a slot declared i1.
function @byte(%x : u8) -> u8 [no_inline=yes] {
  slot $flag : i1
  block ^entry:
    store u8 %x, $flag
    %raw = load u8 $flag
    %bit = load i1 $flag
    %low = convert zext u8 i1 %bit
    %high = binary xor u8 %raw, %low
    return u8 %high
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %high = call u8 @byte(255)
    %kept = cmp eq u8 %high, 254
    branch %kept, ^loop, ^fail
  block ^loop:
    %x = phi i32 [^entry: -128, ^step: %next]
    %got = call i32 @inside(%x)
    %offset = binary sub i32 %x, 1
    %hit = cmp ult i32 %offset, 3
    %want = select i32 %hit, 7, 11
    %ok = cmp eq i32 %got, %want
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
