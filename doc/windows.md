# The Windows target for C and C++

`--target=x86_64-pc-windows-msvc -c` writes a COFF object with Microsoft's
names, class layout, calling convention, vftables, RTTI, exception tables and
unwind data. It links with objects of MSVC and Clang. `urc` does not link for
this target: use `lld-link` or Microsoft's linker. Any host can write the
objects. Building `urc` itself on Windows uses the `x86_64-pc-windows-gnu` Rust
toolchain; set `CPPGM_BUILD_HOST_CXX` to a C++ compiler that answers
`-dM -E`, such as `clang++ --target=x86_64-pc-windows-msvc`.

The backend parts are separate from the other targets: names, layout, vftables,
exceptions, intrinsics and linker directives in the `microsoft` modules of
`crates/frontend-cpp/src`, and the COFF writer and the unwind data in
`crates/codegen-native/src/native/object`.

## The clang-cl driver mode

`urc --driver-mode=cl`, or a copy of `urc` with a name that ends in `cl`, reads
the command line of clang-cl, with nested `@file` response files:

```text
urc-cl /c /std:c++20 /O2 /I include /DNAME=1 /Foout/a.obj a.cpp
```

`/c` or `/Zs` is required. Options that change nothing in the object are
accepted and ignored. An option that would change its meaning and is not
implemented is an error, such as `/clr` and `/vmg`. `/sourceDependencies file`
writes the headers of a compile as `cl` does, in JSON.

No debug information is written. `-fms-build-info` makes the object say how it
was built: the compiler, the command line, the folder, the source and the files
it includes, without system headers and those of a precompiled header. Tools that
compile a source again to patch a running program need this, and functions that
can be patched (`/hotpatch`). `/Z7` does the same.

## Precompiled headers

`urc` for Windows hosts can save its state after a header and go on from it in
later compiles:

```sh
urc --target=x86_64-pc-windows-msvc -std=c++20 -x c++-header all.h -o all.h.pch
urc --target=x86_64-pc-windows-msvc -std=c++20 -include-pch all.h.pch -c a.cpp -o a.obj
```

In the clang-cl mode, `/Yc`, `/Yu` and `/Fp` do the same, and a first `/FI x.h`
uses `x.h.pch` beside it if that exists, as clang-cl does. The object is the
same, byte for byte, as with the header read as text. As in clang-cl, `/Yc`
instantiates the templates that the header uses, so that the units need not do
it again. A name in such a template that only a unit declares is then an error;
`/clang:-fno-pch-instantiate-templates` leaves the templates to the units.
Without `/Yc`, `-fpch-instantiate-templates` asks for it.

The file is an image of the compiler's memory. It is mapped at the address it
was written from, and only the parts that a compile writes become its own
memory, so compiles that run side by side share the rest and commit nothing for
it. It is several times larger than Clang's. It serves only the executable
that wrote it. Before use, `urc` checks the options, the files that were read
and the include searches that were made. If one of them differs, it prints a
note with the reason and reads the header as text. Warning options may differ,
and so may include folders where that leads to the same files. A header that
uses `#embed` cannot be saved.

Where a build system keeps track of the headers, `-Xclang -fno-validate-pch`
makes `urc` trust the file, as it does with Clang: it looks at no header and no
include folder of the saved part, which may have changed or be missing. Only the
options, the working folder and the executable still have to agree.

A file serves other machines too, such as the helpers of a distributed build,
if they run the same executable in the same working folder. Their version of
Windows does not matter, and Wine will do.

## What is missing

* Debug information (CodeView).
* `__try` in a function with objects that have destructors, when exceptions are
  on, and C++ exception handling inside `__try`. In a `__try` block, `alloca`,
  `setjmp`, `va_start`, a computed `goto` and inline assembly with local
  operands.
* `_Complex`, 32-byte vectors passed by value, `va_arg` of vectors and of member
  pointers. `__vectorcall` is ignored.
* `/arch:` is ignored: the code is for the base x86-64 processor, and macros such
  as `__AVX2__` are not defined. A function can still use the intrinsics.
* Pointers to data members of a class with virtual bases, variadic constructors
  of such a class, and covariant results through a virtual base.
* `#pragma code_seg`, and the flags of `#pragma section`, are ignored.

`make validation FEATURES="x86_64-windows"` runs the
[checks](../validation/suite/x86_64-windows/README.md). On a Windows host,
`validation/suite/scripts/run_x86_64_windows.py` also links and runs them, as
the `windows-cpp` job of CI does.
