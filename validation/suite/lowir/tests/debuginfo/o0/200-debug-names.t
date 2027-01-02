debug_unit 28 "src/lib.rs" "a \"producer\"" "/build/here" @main
debug_space 1 0 "shapes"
debug_space 2 1 "{impl#0}"
debug_type 1 1 4 0 0 0 4 0 0 0 "u32"
debug_type 2 8 0 0 0 0 8 0 0 0 "Shape"
debug_type 3 12 0 4 1 0 0 0 0 0 ""
debug_type 4 20 0 2 3 0 0 0 0 0 ""
debug_type 5 21 0 4 0 0 0 0 0 0 ""
debug_type 6 12 0 5 7 0 0 32 0 0 "side"
debug_type 7 1 9 0 0 0 4 0 0 0 "char"
debug_type 8 21 0 4 0 128 0 0 0 0 ""
debug_type 9 22 0 2 1 0 0 0 0 0 "T"
debug_type 10 19 0 2 1 0 0 0 0 0 "area"
debug_type 11 5 0 0 1 1 0 0 0 0 ""
function @area(%self : ptr, %by : i32) -> i32 !dbg(src/shapes.rs, 7, 5) {
  slot $self : ptr
  slot $both : obj<8x4>
  block ^entry:
    store ptr %self, $self !dbg(src/shapes.rs, 7, 5)
    %held = load ptr $self !dbg(src/shapes.rs, 7, 0)
    store ptr %held, $both !dbg(src/shapes.rs, 7, 0)
    return i32 %by !dbg(src/shapes.rs, 8, 9, 1)
}
function @main() -> i64 !dbg(src/lib.rs, 1, 1) {
  block ^entry:
    return i64 0 !dbg(src/lib.rs, 2, 5)
}
function @plain() -> void {
  block ^entry:
    return void
}
debug_function @area 2 "area" 10
debug_function @main 0 "main"
debug_scope 1 @area 0
debug_local @area 0 2 0 1 1 0 "self" !dbg(src/shapes.rs, 7, 13)
debug_local @area 1 1 1 0 0 4 "high" !dbg(src/shapes.rs, 8, 13)
debug_local @area 1 1 1 0 3 8 "far"
debug_local @area 1 1 1 "both"
