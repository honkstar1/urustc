debug_unit 28 "slots.rs" "a compiler" "/build"
debug_type 1 1 4 0 0 0 8 0 0 0 "u64"

function @read(%p : ptr) -> i64 [no_inline=yes] !dbg(slots.rs, 1, 1) {
  block ^entry:
    %v = load i64 %p !dbg(slots.rs, 2, 5)
    return i64 %v !dbg(slots.rs, 3, 1)
}

function @either(%flag : i1, %x : i64) -> i64 [no_inline=yes] !dbg(slots.rs, 5, 1) {
  slot $first : i64
  slot $second : i64
  slot $alone : i64
  block ^entry:
    store i64 %x, $alone !dbg(slots.rs, 6, 9)
    %pa = addr $alone !dbg(slots.rs, 7, 10)
    %a = call i64 @read(%pa) !dbg(slots.rs, 7, 5)
    branch %flag, ^left, ^right !dbg(slots.rs, 8, 8)
  block ^left:
    store i64 %a, $first !dbg(slots.rs, 9, 13)
    %pf = addr $first !dbg(slots.rs, 10, 14)
    %f = call i64 @read(%pf) !dbg(slots.rs, 10, 9)
    return i64 %f !dbg(slots.rs, 16, 1)
  block ^right:
    %b = binary add i64 %a, 3 !dbg(slots.rs, 12, 22)
    store i64 %b, $second !dbg(slots.rs, 12, 13)
    %ps = addr $second !dbg(slots.rs, 13, 14)
    %s = call i64 @read(%ps) !dbg(slots.rs, 13, 9)
    %t = binary add i64 %s, 1 !dbg(slots.rs, 14, 9)
    return i64 %t !dbg(slots.rs, 16, 1)
}

function @main() -> i64 [role=entry] !dbg(slots.rs, 18, 1) {
  block ^entry:
    %a = call i64 @either(1, 4) !dbg(slots.rs, 19, 5)
    %b = call i64 @either(0, 4) !dbg(slots.rs, 20, 5)
    %c = binary sub i64 %b, %a !dbg(slots.rs, 21, 5)
    %d = binary sub i64 %c, 4 !dbg(slots.rs, 21, 5)
    return i64 %d !dbg(slots.rs, 22, 1)
}
debug_local @either 0 1 0 "first" !dbg(slots.rs, 9, 13)
debug_local @either 1 1 0 "second" !dbg(slots.rs, 12, 13)
debug_local @either 2 1 0 "alone" !dbg(slots.rs, 6, 9)
