debug_unit 28 "a.rs" "p" "/d"
debug_type 1 1 4 0 0 0 4 0 0 0 "u32"
function @main() -> i64 {
  slot $a : i32
  block ^entry:
    return i64 0
}
debug_local @main 0 1 0 0 4 0 "a"
