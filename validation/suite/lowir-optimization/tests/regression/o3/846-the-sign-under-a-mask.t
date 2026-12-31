# Two bytes make up a number, and a mask reads only the upper one, so the lower
# one can go (@magnitude, @unsigned). The bytes are joined without a sign. If the
# mask keeps the top bit of a signed number, the value needs its type (@sign,
# @upper, @small): a register extends an unsigned number with zeros, and the
# shift that follows copies the sign.
function @magnitude(%high : u8, %low : u8) -> i16 [no_inline=yes] {
  block ^entry:
    %h = convert zext u16 u8 %high
    %l = convert zext u16 u8 %low
    %up = binary shl u16 %h, 8
    %both = binary or u16 %up, %l
    %x = copy i16 %both
    %m = binary and i16 %x, 32512
    %r = binary shr i16 %m, 5
    return i16 %r
}

function @unsigned(%high : u8, %low : u8) -> u16 [no_inline=yes] {
  block ^entry:
    %h = convert zext u16 u8 %high
    %l = convert zext u16 u8 %low
    %up = binary shl u16 %h, 8
    %both = binary or u16 %up, %l
    %m = binary and u16 %both, 32768
    %r = binary ushr u16 %m, 13
    return u16 %r
}

function @sign(%high : u8, %low : u8) -> i16 [no_inline=yes] {
  block ^entry:
    %h = convert zext u16 u8 %high
    %l = convert zext u16 u8 %low
    %up = binary shl u16 %h, 8
    %both = binary or u16 %up, %l
    %x = copy i16 %both
    %m = binary and i16 %x, -32768
    %r = binary shr i16 %m, 13
    return i16 %r
}

function @upper(%high : u8, %low : u8) -> i16 [no_inline=yes] {
  block ^entry:
    %h = convert zext u16 u8 %high
    %l = convert zext u16 u8 %low
    %up = binary shl u16 %h, 8
    %both = binary or u16 %up, %l
    %x = copy i16 %both
    %m = binary and i16 %x, -256
    %r = binary shr i16 %m, 5
    return i16 %r
}

function @small(%high : u8, %low : u8) -> i8 [no_inline=yes] {
  block ^entry:
    %l = binary and u8 %low, 15
    %up = binary shl u8 %high, 4
    %both = binary or u8 %up, %l
    %x = copy i8 %both
    %m = binary and i8 %x, -128
    %r = binary shr i8 %m, 5
    return i8 %r
}
