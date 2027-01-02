debug_unit 28 "pair.rs" "a compiler" "/build" @main
debug_type 1 1 7 0 0 0 1 0 0 0 "u8"
function @pair(%value : u8) -> i128 !dbg(pair.rs, 1, 1) {
  slot $value : u8
  slot $made : obj<16x8>
  block ^entry:
    store u8 %value, $value !dbg(pair.rs, 1, 1)
    %first = load u8 $value !dbg(pair.rs, 2, 6)
    %second = load u8 $value !dbg(pair.rs, 2, 13)
    %made = addr $made !dbg(pair.rs, 2, 5)
    %items = index inbounds u8 %made, 8 !dbg(pair.rs, 2, 5)
    store u8 %first, %items !dbg(pair.rs, 2, 5)
    %next = index inbounds u8 %items, 1 !dbg(pair.rs, 2, 5)
    store u8 %second, %next !dbg(pair.rs, 2, 5)
    store i64 0, $made !dbg(pair.rs, 2, 5)
    %result = load i128 $made !dbg(pair.rs, 3, 1)
    return i128 %result !dbg(pair.rs, 3, 1)
}
function @main() -> i64 [role=entry] {
  slot $both : obj<16x8>
  block ^entry:
    %made = call i128 @pair(7)
    store i128 %made, $both
    %both = addr $both
    %second = index inbounds u8 %both, 9
    %byte = load u8 %second
    %result = convert zext i64 u8 %byte
    return i64 %result
}
debug_function @pair 0 "pair"
debug_function @main 0 "main"
debug_local @pair 0 1 0 1 "value" !dbg(pair.rs, 1, 9)
debug_local @pair 1 0 0 0 "made" !dbg(pair.rs, 2, 5)
