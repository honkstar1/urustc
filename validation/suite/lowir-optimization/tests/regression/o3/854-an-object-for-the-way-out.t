# An object is put together and copied to where it goes. Only the cleanup of a call
# in between takes its address (@hand_on, @through). The cleanup can have a copy
# of its own, made where it begins, and the other path then stores the three
# values where they go. If the object may have changed since the exception was
# thrown (@changed), a copy made there would be wrong. An address with an index
# that varies (@indexed) has to keep the index.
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

function @release(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %p8 = index i8 %p, 8
    %b = load i64 %p8
    %p16 = index i8 %p, 16
    %c = load u32 %p16
    %cw = convert zext i64 u32 %c
    %b10 = binary mul i64 %b, 100
    %c100 = binary mul i64 %cw, 10000
    %ab = binary add i64 %a, %b10
    %abc = binary add i64 %ab, %c100
    store i64 %abc, @cleaned
    return void
}

function @hand_on(%out : ptr, %x : i64, %y : i64) -> i64 [no_inline=yes] {
  slot $it : obj<24x8>
  block ^entry:
    %it = addr $it
    store i64 %x, %it
    %second = index i8 %it, 8
    store i64 7, %second
    %third = index i8 %it, 16
    store u32 5, %third
    eh_cleanup ^drop
    %r = call i64 @step(%y)
    eh_end
    copyobj 24x8 %it, %out
    return i64 %r
  block ^drop:
    call void @release(%it)
    eh_end
    resume
}

# Has a cleanup of its own, which goes on to that of its caller.
function @noted(%y : i64) -> i64 [binding=internal, inline_hint=yes] {
  block ^entry:
    eh_cleanup ^cleanup
    %r = call i64 @step(%y)
    eh_end
    return i64 %r
  block ^cleanup:
    store i64 1, @cleaned
    eh_end
    resume
}

function @through(%out : ptr, %x : i64, %y : i64) -> i64 [no_inline=yes] {
  slot $it : obj<24x8>
  block ^entry:
    %it = addr $it
    store i64 %x, %it
    %second = index i8 %it, 8
    store i64 7, %second
    %third = index i8 %it, 16
    store u32 5, %third
    eh_cleanup ^drop
    %q = call i64 @noted(%y)
    %r = call i64 @step(%q)
    eh_end
    copyobj 24x8 %it, %out
    return i64 %r
  block ^drop:
    call void @release(%it)
    eh_end
    resume
}

# Its cleanup writes the word.
function @doubled(%p : ptr, %y : i64) -> i64 [binding=internal, inline_hint=yes] {
  block ^entry:
    eh_cleanup ^cleanup
    %r = call i64 @step(%y)
    eh_end
    return i64 %r
  block ^cleanup:
    %old = load i64 %p
    %new = binary add i64 %old, %old
    store i64 %new, %p
    eh_end
    resume
}

function @changed(%out : ptr, %x : i64, %y : i64) -> i64 [no_inline=yes] {
  slot $it : obj<24x8>
  block ^entry:
    %it = addr $it
    store i64 %x, %it
    %second = index i8 %it, 8
    store i64 7, %second
    %third = index i8 %it, 16
    store u32 5, %third
    eh_cleanup ^drop
    %q = call i64 @doubled(%second, %y)
    %r = call i64 @step(%q)
    eh_end
    copyobj 24x8 %it, %out
    return i64 %r
  block ^drop:
    call void @release(%it)
    eh_end
    resume
}

function @indexed(%out : ptr, %x : i64, %y : i64) -> i64 [no_inline=yes] {
  slot $it : obj<24x8>
  block ^entry:
    %it = addr $it
    store i64 %x, %it
    %second = index i8 %it, 8
    store i64 7, %second
    %third = index i8 %it, 16
    store u32 5, %third
    %k = binary and i64 %x, 3
    %at = index i8 %it, %k
    eh_cleanup ^drop
    %r = call i64 @step(%y)
    eh_end
    copyobj 24x8 %it, %out
    return i64 %r
  block ^drop:
    store u8 1, %at
    call void @release(%it)
    eh_end
    resume
}

function @run_hand_on(%x : i64, %y : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $out : obj<24x8>
  block ^entry:
    %out = addr $out
    store i64 0, @cleaned
    eh_try ^caught
    %r = call i64 @hand_on(%out, %x, %y)
    eh_end
    call void @release(%out)
    %kept = load i64 @cleaned
    %all = binary add i64 %r, %kept
    return i64 %all
  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %e = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%e)
    call void @__external_runtime____cxa_end_catch()
    %c = load i64 @cleaned
    return i64 %c
}

function @run_through(%x : i64, %y : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $out : obj<24x8>
  block ^entry:
    %out = addr $out
    store i64 0, @cleaned
    eh_try ^caught
    %r = call i64 @through(%out, %x, %y)
    eh_end
    call void @release(%out)
    %kept = load i64 @cleaned
    %all = binary add i64 %r, %kept
    return i64 %all
  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %e = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%e)
    call void @__external_runtime____cxa_end_catch()
    %c = load i64 @cleaned
    return i64 %c
}

function @run_changed(%x : i64, %y : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $out : obj<24x8>
  block ^entry:
    %out = addr $out
    store i64 0, @cleaned
    eh_try ^caught
    %r = call i64 @changed(%out, %x, %y)
    eh_end
    call void @release(%out)
    %kept = load i64 @cleaned
    %all = binary add i64 %r, %kept
    return i64 %all
  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %e = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%e)
    call void @__external_runtime____cxa_end_catch()
    %c = load i64 @cleaned
    return i64 %c
}

function @run_indexed(%x : i64, %y : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $out : obj<24x8>
  block ^entry:
    %out = addr $out
    store i64 0, @cleaned
    eh_try ^caught
    %r = call i64 @indexed(%out, %x, %y)
    eh_end
    call void @release(%out)
    %kept = load i64 @cleaned
    %all = binary add i64 %r, %kept
    return i64 %all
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
    %r0 = call i64 @run_hand_on(4, 2)
    %c0 = cmp eq i64 %r0, 50710
    %a0 = copy i32 %c0
    %r1 = call i64 @run_hand_on(4, 13)
    %c1 = cmp eq i64 %r1, 50704
    %a1 = binary and i32 %a0, %c1
    %r2 = call i64 @run_through(4, 2)
    %c2 = cmp eq i64 %r2, 50722
    %a2 = binary and i32 %a1, %c2
    %r3 = call i64 @run_through(4, 13)
    %c3 = cmp eq i64 %r3, 50704
    %a3 = binary and i32 %a2, %c3
    %r4 = call i64 @run_changed(4, 2)
    %c4 = cmp eq i64 %r4, 50722
    %a4 = binary and i32 %a3, %c4
    %r5 = call i64 @run_changed(4, 13)
    %c5 = cmp eq i64 %r5, 51404
    %a5 = binary and i32 %a4, %c5
    %r6 = call i64 @run_indexed(6, 2)
    %c6 = cmp eq i64 %r6, 50712
    %a6 = binary and i32 %a5, %c6
    %r7 = call i64 @run_indexed(6, 13)
    %c7 = cmp eq i64 %r7, 116242
    %a7 = binary and i32 %a6, %c7
    %bad = binary xor i32 %a7, 1
    return i32 %bad
}
