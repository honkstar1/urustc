# A narrow operand is widened first.
function @narrow(%x : u8) -> u8 {
  block ^entry:
    %n = unary tzcnt u8 %x
    return u8 %n
}
