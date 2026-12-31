# A parameter can say that the callee keeps no pointer into the object behind
# it. The fact stands beside those about aliases and bytes, in this order.
function @sum(%ret : ptr [unkept=yes, object_bytes=16, alias=exclusive_result, pass=indirect_result],
              %from : ptr [alias=exclusive, object_bytes=16, unkept=yes],
              %more : ptr [unkept=yes]) -> void {
  block ^entry:
    %a = load i64 %from
    %at = index i64 %from, 1
    %b = load i64 %at
    %c = load i64 %more
    %x = binary add i64 %a, %b
    %y = binary add i64 %x, %c
    store i64 %x, %ret
    %to = index i64 %ret, 1
    store i64 %y, %to
    return void
}

function @main() -> i32 {
  slot $from : obj<16x8>
  slot $more : i64
  slot $ret : obj<16x8>
  block ^entry:
    %f = addr $from
    store i64 5, %f
    %g = index i64 %f, 1
    store i64 6, %g
    store i64 7, $more
    %m = addr $more
    %r = addr $ret
    call void @sum(%r, %f, %m)
    %a = load i64 %r
    %q = index i64 %r, 1
    %b = load i64 %q
    %s = binary add i64 %a, %b
    %wrong = cmp ne i64 %s, 29
    %status = convert zext i32 i1 %wrong
    return i32 %status
}
