# The bits of a float and an integer of the same size are the same in memory, but
# not in registers: they live in different ones. What was computed can be stored
# as what it is.

function @stored_sum(%p : ptr, %x : f32, %y : f32) -> void [no_inline=yes] {
  block ^entry:
    %sum = binary add f32 %x, %y
    %bits = copy u32 %sum
    store i32 %bits, %p
    return void
}

function @stored_mix(%p : ptr, %x : i64, %y : i64) -> void [no_inline=yes] {
  block ^entry:
    %mix = binary xor i64 %x, %y
    %float = copy f64 %mix
    store typed f64 %float, %p
    return void
}

# Both the bits and the float are wanted.
function @stored_and_read(%p : ptr, %x : f32, %y : f32) -> i32 [no_inline=yes] {
  block ^entry:
    %sum = binary add f32 %x, %y
    %bits = copy u32 %sum
    store i32 %bits, %p
    %odd = binary and i32 %bits, 1
    return i32 %odd
}

# Nothing is computed here, so either kind of register does for both sides.
function @copied(%p : ptr, %q : ptr) -> void [no_inline=yes] {
  block ^entry:
    %x = load f32 %p
    %bits = copy u32 %x
    store i32 %bits, %q
    return void
}

# A volatile access stays as it is written.
function @volatile_store(%p : ptr, %x : f32, %y : f32) -> void [no_inline=yes] {
  block ^entry:
    %sum = binary add f32 %x, %y
    %bits = copy u32 %sum
    store volatile i32 %bits, %p
    return void
}

function @main() -> i32 {
  slot $a : obj<16x8>
  block ^entry:
    %at = addr $a
    call void @stored_sum(%at, 1f, 2f)
    %three = load f32 $a
    %ok1 = cmp eq f32 %three, 3f
    branch %ok1, ^second, ^bad
  block ^second:
    call void @stored_mix(%at, 4611686018427387903, 1)
    %mixed = load i64 $a
    %ok2 = cmp eq i64 %mixed, 4611686018427387902
    branch %ok2, ^third, ^bad
  block ^third:
    %odd = call i32 @stored_and_read(%at, 0.5f, 0.25f)
    %bits = load i32 $a
    %ok3 = cmp eq i32 %bits, 1061158912
    branch %ok3, ^fourth, ^bad
  block ^fourth:
    %next = index i64 %at, 1
    call void @copied(%at, %next)
    %same = load i32 %next
    %ok4 = cmp eq i32 %same, 1061158912
    branch %ok4, ^fifth, ^bad
  block ^fifth:
    call void @volatile_store(%at, 4f, 4f)
    %eight = load f32 $a
    %ok5 = cmp eq f32 %eight, 8f
    branch %ok5, ^good, ^bad
  block ^good:
    return i32 %odd
  block ^bad:
    return i32 1
}
