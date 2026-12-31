# `take` moves an option out and leaves `None`. That is a tag in a new object,
# whose other words nobody has written, and a copy of the whole object. Only the
# tag has to be stored (@take), also after a second copy (@twice). A word that is
# written on one path has a value on that path (@one_path), and what the caller
# finds behind the tag is stored if the program has written it (@written).
function @take(%result : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=24], %place : ptr [alias=exclusive, object_bytes=24]) -> void [no_inline=yes] {
  slot $none : obj<24x8>
  block ^entry:
    store i64 0, $none
    copyobj 24x8 %place, %result
    %n = addr $none
    copyobj 24x8 %n, %place
    return void
}

function @twice(%place : ptr [alias=exclusive, object_bytes=24]) -> i64 [no_inline=yes] {
  slot $none : obj<24x8>
  slot $other : obj<24x8>
  block ^entry:
    %old = load i64 %place
    store i64 0, $none
    %n = addr $none
    %o = addr $other
    copyobj 24x8 %n, %o
    copyobj 24x8 %o, %place
    return i64 %old
}

function @one_path(%place : ptr [alias=exclusive, object_bytes=16], %some : i1, %x : i64) -> void [no_inline=yes] {
  slot $new : obj<16x8>
  block ^entry:
    %n = addr $new
    branch %some, ^full, ^empty
  block ^full:
    store i64 1, %n
    %value = index i8 %n, 8
    store i64 %x, %value
    jump ^done
  block ^empty:
    store i64 0, %n
    jump ^done
  block ^done:
    copyobj 16x8 %n, %place
    return void
}

function @written(%place : ptr [alias=exclusive, object_bytes=24]) -> void [no_inline=yes] {
  slot $new : obj<24x8>
  block ^entry:
    zeroinit 24x8 $new
    %n = addr $new
    %last = index i8 %n, 16
    store i64 7, %last
    copyobj 24x8 %n, %place
    return void
}
