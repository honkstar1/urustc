# The four words of a vector in another order. EXT, REV64, ZIP1, ZIP2, TRN1, TRN2
# and UZP2 do in one instruction what would take a move of each word.
function @one_down(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pshufd %a, 57
    store v128 %r, %o
    return void
}
function @halves_swapped(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pshufd %a, 78
    store v128 %r, %o
    return void
}
function @one_up(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pshufd %a, 147
    store v128 %r, %o
    return void
}
function @neighbors_swapped(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pshufd %a, 177
    store v128 %r, %o
    return void
}
function @low_half_twice(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pshufd %a, 80
    store v128 %r, %o
    return void
}
function @high_half_twice(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pshufd %a, 250
    store v128 %r, %o
    return void
}
function @even_twice(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pshufd %a, 160
    store v128 %r, %o
    return void
}
function @odd_twice(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pshufd %a, 245
    store v128 %r, %o
    return void
}
function @odd_ones(%o : ptr, %p : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pshufd %a, 221
    store v128 %r, %o
    return void
}
# Each bit of a mask takes the bit of one of two vectors. The mask, the first and the
# second are each the last of their kind in one of these, so that BSL, BIT and BIF
# can overwrite them.
function @chosen(%o : ptr, %p : ptr, %q : ptr, %m : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %mask = load v128 %m
    %x = vector pand %mask, %a
    %y = vector pandn %mask, %b
    %r = vector por %x, %y
    store v128 %r, %o
    return void
}
function @chosen_first(%o : ptr, %p : ptr, %q : ptr, %m : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %mask = load v128 %m
    %x = vector pand %a, %mask
    %y = vector pandn %mask, %b
    %r = vector por %y, %x
    %s = vector paddd %r, %mask
    %t = vector pxor %s, %b
    store v128 %t, %o
    return void
}
