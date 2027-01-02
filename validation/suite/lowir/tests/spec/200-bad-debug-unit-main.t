declare function @elsewhere() -> void
debug_unit 28 "a.rs" "p" "/d" @elsewhere
function @main() -> i64 {
  block ^entry:
    return i64 0
}
