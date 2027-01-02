# Many rows are empty here, and then the header of the outer loop passes the inner
# one. The blocks that go on to the next row from there can stand in front of the
# header: the jump to them is then the only one that is taken.
global @words : obj<48x8> [binding=internal] = {
  i64 1
  i64 2
  i64 3
  i64 4
  i64 5
  i64 6
}

# Sums the words of all rows. A row is an address and a number of words.
function @sum(%rows : ptr, %end : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^row
  block ^row:
    %at = phi ptr [^entry: %rows, ^next: %then, ^empty: %then2]
    %s = phi i64 [^entry: 0, ^next: %u, ^empty: %s]
    %first = load ptr %at
    %e = index i8 %at, 8
    %count = load i64 %e
    %bytes = binary mul i64 %count, 8
    %last = index i8 %first, %bytes
    %none = cmp eq i64 %count, 0
    branch %none, ^empty, ^word
  block ^word:
    %p = phi ptr [^row: %first, ^word: %q]
    %t = phi i64 [^row: %s, ^word: %u]
    %w = load i64 %p
    %m = binary mul i64 %w, 3
    %u = binary xor i64 %t, %m
    %q = index i8 %p, 8
    %done = cmp eq ptr %q, %last
    branch %done, ^next, ^word
  block ^next:
    %then = index i8 %at, 16
    %over = cmp eq ptr %then, %end
    branch %over, ^out, ^row
  block ^empty:
    %then2 = index i8 %at, 16
    %over2 = cmp eq ptr %then2, %end
    branch %over2, ^out, ^row
  block ^out:
    %total = phi i64 [^next: %u, ^empty: %s]
    return i64 %total
}

function @main() -> i32 [role=entry] {
  slot $rows : obj<80x8>
  block ^entry:
    %rows = addr $rows
    %w = addr @words
    %w2 = index i8 %w, 16
    store ptr %w, %rows
    %a = index i8 %rows, 8
    store i64 0, %a
    %b = index i8 %rows, 16
    store ptr %w, %b
    %c = index i8 %rows, 24
    store i64 2, %c
    %d = index i8 %rows, 32
    store ptr %w2, %d
    %e = index i8 %rows, 40
    store i64 0, %e
    %f = index i8 %rows, 48
    store ptr %w2, %f
    %g = index i8 %rows, 56
    store i64 4, %g
    %h = index i8 %rows, 64
    store ptr %w, %h
    %i = index i8 %rows, 72
    store i64 0, %i
    %end = index i8 %rows, 80
    %all = call i64 @sum(%rows, %end)
    %one = index i8 %rows, 16
    %zero = call i64 @sum(%rows, %one)
    %bad = binary xor i64 %all, 29
    %r = binary add i64 %bad, %zero
    %code = convert trunc i32 i64 %r
    return i32 %code
}
