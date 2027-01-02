debug_unit 28 "copies.rs" "a compiler" "/build" @main
debug_space 1 0 "copies"
debug_type 1 1 4 0 0 0 1 0 0 0 "u8"
debug_type 2 2 0 0 1 0 8 0 0 0 "*mut u8"
debug_type 3 1 4 0 0 0 8 0 0 0 "u64"
declare function @malloc(%size : i64) -> ptr [linkage=c, binding=strong]
declare function @free(%p : ptr) -> void [linkage=c, binding=strong]

function @fill(%out : ptr, %n : i64) -> i64 [binding=internal, no_inline=yes] !dbg(copies.rs, 3, 1) {
  block ^entry:
    jump ^header !dbg(copies.rs, 4, 5)

  block ^header:
    %i = phi i64 [^entry: 0, ^body: %next] !dbg(copies.rs, 4, 9)
    %more = cmp ult i64 %i, %n !dbg(copies.rs, 4, 14)
    branch %more, ^body, ^exit !dbg(copies.rs, 4, 14)

  block ^body:
    %at = index i8 %out, %i !dbg(copies.rs, 5, 9)
    %low = convert trunc u8 i64 %i !dbg(copies.rs, 5, 20)
    %value = binary mul u8 %low, 7 !dbg(copies.rs, 5, 20)
    store u8 %value, %at !dbg(copies.rs, 5, 9)
    %next = binary add i64 %i, 1 !dbg(copies.rs, 4, 14)
    jump ^header !dbg(copies.rs, 6, 5)

  block ^exit:
    %sum = binary add i64 %n, 5 !dbg(copies.rs, 7, 5)
    return i64 %sum !dbg(copies.rs, 8, 1)
}

function @unread(%n : i64) -> i64 [no_inline=yes] !dbg(copies.rs, 10, 1) {
  slot $buffer : ptr

  block ^entry:
    %p = call ptr @malloc(%n) !dbg(copies.rs, 11, 18)
    store ptr %p, $buffer !dbg(copies.rs, 11, 9)
    %buffer = load ptr $buffer !dbg(copies.rs, 12, 18)
    %sum = call i64 @fill(%buffer, %n) !dbg(copies.rs, 12, 13)
    call void @free(%buffer) !dbg(copies.rs, 13, 5)
    return i64 %sum !dbg(copies.rs, 14, 1)
}

function @main() -> i64 [role=entry] !dbg(copies.rs, 16, 1) {
  block ^entry:
    %p = call ptr @malloc(8) !dbg(copies.rs, 17, 13)
    %a = call i64 @fill(%p, 8) !dbg(copies.rs, 18, 13)
    %x = load u8 %p !dbg(copies.rs, 19, 13)
    %y = convert zext i64 u8 %x !dbg(copies.rs, 19, 13)
    %b = call i64 @unread(%y) !dbg(copies.rs, 20, 13)
    %c = binary sub i64 %a, %b !dbg(copies.rs, 21, 5)
    %d = binary sub i64 %c, 1 !dbg(copies.rs, 21, 5)
    return i64 %d !dbg(copies.rs, 22, 1)
}
debug_function @fill 1 "fill"
debug_function @unread 1 "unread"
debug_function @main 1 "main"
debug_local @unread 0 2 0 "buffer" !dbg(copies.rs, 11, 9)
