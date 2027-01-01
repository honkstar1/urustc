# The cleanup of the second call reads a slot that is written after the first
# call has returned. It always finds that value (@guarded), so the slot can go.
# A cleanup that either call can enter needs the slot (@either, @open), also
# where other blocks write it while the cleanup stands (@across).
declare global @__external_rtti_vtable____class_type_info [role=rtti_class, binding=strong, object=_ZTVN10__cxxabiv117__class_type_infoE]

declare function @__external_runtime____cxa_allocate_exception(%arg0 : i64) -> ptr [role=eh_allocate_exception, linkage=c, binding=strong, object=__cxa_allocate_exception]
declare function @__external_runtime____cxa_throw(%arg0 : ptr, %arg1 : ptr, %arg2 : ptr) -> void [return=noreturn, role=eh_throw, linkage=c, binding=strong, object=__cxa_throw]
declare function @__external_runtime____cxa_begin_catch(%arg0 : ptr) -> ptr [role=eh_begin_catch, linkage=c, binding=strong, object=__cxa_begin_catch]
declare function @__external_runtime____cxa_end_catch() -> void [role=eh_end_catch, linkage=c, binding=strong, object=__cxa_end_catch]

global @__typeinfo_name__struct_Err [storage=readonly, binding=weak, object=_ZTS3Err] = {
  i8 51
  i8 69
  i8 114
  i8 114
  i8 0
}
global @__rtti_struct_Err [storage=readonly, binding=weak, object=_ZTI3Err] = {
  ptr addr @__external_rtti_vtable____class_type_info + 16
  ptr addr @__typeinfo_name__struct_Err
}

global @cleaned : i64 [binding=internal] = zero

# Throws 13 and returns three times any other number.
function @step(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %bad = cmp eq i64 %x, 13
    branch %bad, ^throw, ^done
  block ^throw:
    %e = call ptr @__external_runtime____cxa_allocate_exception(8)
    store i64 -1, %e
    %info = addr @__rtti_struct_Err
    call void @__external_runtime____cxa_throw(%e, %info, 0)
    unreachable
  block ^done:
    %r = binary mul i64 %x, 3
    return i64 %r
}

function @guarded(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  slot $left : i64
  block ^entry:
    eh_cleanup ^first
    %a = call i64 @step(%x)
    eh_end
    store i64 %a, $left
    eh_cleanup ^second
    %b = call i64 @step(%y)
    eh_end
    %s = binary add i64 %a, %b
    return i64 %s
  block ^first:
    store i64 1, @cleaned
    eh_end
    resume
  block ^second:
    %l = load i64 $left
    store i64 %l, @cleaned
    eh_end
    resume
}

function @either(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  slot $left : i64
  block ^entry:
    store i64 %y, $left
    eh_cleanup ^cleanup
    %a = call i64 @step(%x)
    eh_end
    store i64 %a, $left
    eh_cleanup ^cleanup
    %b = call i64 @step(%y)
    eh_end
    %s = binary add i64 %a, %b
    return i64 %s
  block ^cleanup:
    %l = load i64 $left
    store i64 %l, @cleaned
    eh_end
    resume
}

function @open(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  slot $left : i64
  block ^entry:
    store i64 %y, $left
    eh_cleanup ^cleanup
    %a = call i64 @step(%x)
    store i64 %a, $left
    %b = call i64 @step(%y)
    eh_end
    %s = binary add i64 %a, %b
    return i64 %s
  block ^cleanup:
    %l = load i64 $left
    store i64 %l, @cleaned
    eh_end
    resume
}

function @across(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  slot $left : i64
  block ^entry:
    store i64 %y, $left
    eh_cleanup ^cleanup
    %a = call i64 @step(%x)
    %odd = binary and i64 %a, 1
    branch %odd, ^odd, ^even
  block ^odd:
    store i64 %a, $left
    jump ^next
  block ^even:
    store i64 2, $left
    jump ^next
  block ^next:
    %b = call i64 @step(%y)
    eh_end
    %s = binary add i64 %a, %b
    return i64 %s
  block ^cleanup:
    %l = load i64 $left
    store i64 %l, @cleaned
    eh_end
    resume
}

function @run_guarded(%x : i64, %y : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 0, @cleaned
    eh_try ^caught
    %r = call i64 @guarded(%x, %y)
    eh_end
    return i64 %r
  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %e = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%e)
    call void @__external_runtime____cxa_end_catch()
    %c = load i64 @cleaned
    return i64 %c
}

function @run_either(%x : i64, %y : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 0, @cleaned
    eh_try ^caught
    %r = call i64 @either(%x, %y)
    eh_end
    return i64 %r
  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %e = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%e)
    call void @__external_runtime____cxa_end_catch()
    %c = load i64 @cleaned
    return i64 %c
}

function @run_open(%x : i64, %y : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 0, @cleaned
    eh_try ^caught
    %r = call i64 @open(%x, %y)
    eh_end
    return i64 %r
  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %e = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%e)
    call void @__external_runtime____cxa_end_catch()
    %c = load i64 @cleaned
    return i64 %c
}

function @run_across(%x : i64, %y : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 0, @cleaned
    eh_try ^caught
    %r = call i64 @across(%x, %y)
    eh_end
    return i64 %r
  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %e = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%e)
    call void @__external_runtime____cxa_end_catch()
    %c = load i64 @cleaned
    return i64 %c
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %r0 = call i64 @run_guarded(5, 7)
    %c0 = cmp eq i64 %r0, 36
    %a0 = copy i32 %c0
    %r1 = call i64 @run_guarded(13, 7)
    %c1 = cmp eq i64 %r1, 1
    %a1 = binary and i32 %a0, %c1
    %r2 = call i64 @run_guarded(5, 13)
    %c2 = cmp eq i64 %r2, 15
    %a2 = binary and i32 %a1, %c2
    %r3 = call i64 @run_either(5, 7)
    %c3 = cmp eq i64 %r3, 36
    %a3 = binary and i32 %a2, %c3
    %r4 = call i64 @run_either(13, 7)
    %c4 = cmp eq i64 %r4, 7
    %a4 = binary and i32 %a3, %c4
    %r5 = call i64 @run_either(5, 13)
    %c5 = cmp eq i64 %r5, 15
    %a5 = binary and i32 %a4, %c5
    %r6 = call i64 @run_open(5, 7)
    %c6 = cmp eq i64 %r6, 36
    %a6 = binary and i32 %a5, %c6
    %r7 = call i64 @run_open(13, 7)
    %c7 = cmp eq i64 %r7, 7
    %a7 = binary and i32 %a6, %c7
    %r8 = call i64 @run_open(5, 13)
    %c8 = cmp eq i64 %r8, 15
    %a8 = binary and i32 %a7, %c8
    %r9 = call i64 @run_across(13, 7)
    %c9 = cmp eq i64 %r9, 7
    %a9 = binary and i32 %a8, %c9
    %r10 = call i64 @run_across(5, 13)
    %c10 = cmp eq i64 %r10, 15
    %a10 = binary and i32 %a9, %c10
    %r11 = call i64 @run_across(4, 13)
    %c11 = cmp eq i64 %r11, 2
    %a11 = binary and i32 %a10, %c11
    %bad = binary xor i32 %a11, 1
    return i32 %bad
}
