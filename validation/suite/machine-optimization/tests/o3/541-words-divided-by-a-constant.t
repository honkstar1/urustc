# A quotient by 7 needs a factor of 33 bits. With 64-bit registers that is no
# problem: the factor can even be shifted so far up that the quotient is the
# upper half of the product. Numbers of 8 or 16 bits need a short factor only.

global @divisors = {
  u32 7
  u32 50000
  u32 10
  u32 1000003
}

function @sevenths(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %q = binary udiv u32 %x, 7
    return u32 %q
}

function @rest(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %r = binary umod u32 %x, 50000
    return u32 %r
}

function @tenths(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %q = binary udiv u32 %x, 10
    return u32 %q
}

function @large(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %q = binary udiv u32 %x, 1000003
    return u32 %q
}

function @half_word(%x : u16) -> u16 [no_inline=yes] {
  block ^entry:
    %q = binary udiv u16 %x, 7
    return u16 %q
}

function @digit(%x : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %q = binary udiv u8 %x, 10
    return u8 %q
}

# The upper half of the register is not a part of the word.
function @lower_half(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %w = convert trunc u32 i64 %x
    %q = binary udiv u32 %w, 7
    %r = convert zext i64 u32 %q
    return i64 %r
}

# The number of wrong results for %x. The processor divides here, since it reads
# the divisors from memory.
function @wrong(%x : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %at = addr @divisors
    %d7 = load volatile u32 %at
    %at5 = index u32 %at, 1
    %d5 = load volatile u32 %at5
    %at1 = index u32 %at, 2
    %d1 = load volatile u32 %at1
    %atm = index u32 %at, 3
    %dm = load volatile u32 %atm
    %a = call u32 @sevenths(%x)
    %a0 = binary udiv u32 %x, %d7
    %na = cmp ne u32 %a, %a0
    %b = call u32 @rest(%x)
    %b0 = binary umod u32 %x, %d5
    %nb = cmp ne u32 %b, %b0
    %c = call u32 @tenths(%x)
    %c0 = binary udiv u32 %x, %d1
    %nc = cmp ne u32 %c, %c0
    %d = call u32 @large(%x)
    %d0 = binary udiv u32 %x, %dm
    %nd = cmp ne u32 %d, %d0
    %h = convert trunc u16 u32 %x
    %e = call u16 @half_word(%h)
    %ew = convert zext u32 u16 %e
    %hw = convert zext u32 u16 %h
    %e0 = binary udiv u32 %hw, %d7
    %ne = cmp ne u32 %ew, %e0
    %i = convert trunc u8 u32 %x
    %f = call u8 @digit(%i)
    %fw = convert zext u32 u8 %f
    %iw = convert zext u32 u8 %i
    %f0 = binary udiv u32 %iw, %d1
    %nf = cmp ne u32 %fw, %f0
    %wide = convert zext i64 u32 %x
    %full = binary or i64 %wide, -4294967296
    %g = call i64 @lower_half(%full)
    %g0 = convert zext i64 u32 %a0
    %ng = cmp ne i64 %g, %g0
    %s1 = binary or i1 %na, %nb
    %s2 = binary or i1 %nc, %nd
    %s3 = binary or i1 %ne, %nf
    %s4 = binary or i1 %s1, %s2
    %s5 = binary or i1 %s3, %ng
    %s6 = binary or i1 %s4, %s5
    %n = convert zext i32 i1 %s6
    return i32 %n
}

function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^multiples
  # Next to the multiples of each divisor, up to the largest word.
  block ^multiples:
    %i = phi u32 [^entry: 0, ^multiples: %i2]
    %n = phi i32 [^entry: 0, ^multiples: %n8]
    %up = binary sub u32 4294967295, %i
    %w1 = call i32 @wrong(%i)
    %w2 = call i32 @wrong(%up)
    %m7 = binary mul u32 %i, 7000007
    %m6 = binary sub u32 %m7, 1
    %w3 = call i32 @wrong(%m7)
    %w4 = call i32 @wrong(%m6)
    %m5 = binary mul u32 %i, 350000
    %m4 = binary sub u32 %m5, 1
    %w5 = call i32 @wrong(%m5)
    %w6 = call i32 @wrong(%m4)
    %n3 = binary add i32 %n, %w1
    %n4 = binary add i32 %n3, %w2
    %n5 = binary add i32 %n4, %w3
    %n6 = binary add i32 %n5, %w4
    %n7 = binary add i32 %n6, %w5
    %n8 = binary add i32 %n7, %w6
    %i2 = binary add u32 %i, 1
    %more = cmp ult u32 %i2, 13000
    branch %more, ^multiples, ^done
  block ^done:
    %bad = cmp ne i32 %n8, 0
    %status = convert zext i32 i1 %bad
    return i32 %status
}
