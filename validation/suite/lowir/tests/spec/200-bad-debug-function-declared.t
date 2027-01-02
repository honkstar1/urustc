declare function @elsewhere() -> void
debug_unit 28 "a.rs" "p" "/d"
function @main() -> i64 {
  block ^entry:
    return i64 0
}
debug_function @elsewhere 0 "elsewhere"
