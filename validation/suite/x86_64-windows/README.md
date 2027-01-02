# x86-64 Windows target (experimental)

Checks for `--target=x86_64-pc-windows-msvc`: the x64 calling convention, the
Microsoft C++ ABI (classes, member pointers, RTTI, name mangling), start-up and
thread-local data, `__declspec` linkage, stack frames and unwinding, SEH and
the intrinsics. The feature has no course handout.

## Run the checks

```sh
make validation FEATURES="x86_64-windows"
```

Without a Windows linker this compiles both halves of every program to COFF at
`-O0` and `-O2` and checks that each refused source fails with its message.
Nothing is linked or run. These variables add the rest:

| Variable | Meaning |
| --- | --- |
| `CPPGM_WINDOWS_LD` | `lld-link` or a compatible linker. Enables linking |
| `CPPGM_WINDOWS_LIB` | `;`-separated library directories: the MSVC runtime, the SDK's `ucrt` and `um` for x64 |
| `CPPGM_WINDOWS_RUNNER` | Command that runs a Windows program, such as `wine`. Leave it empty on Windows to run directly. Elsewhere, without it, programs are linked but not run |
| `CPPGM_WINDOWS_CXX` | A Clang to pair with, for example `clang`. Arguments after the name are passed on, so `clang -isystem <dir>` can supply headers |
| `CPPGM_WINDOWS_UPDATE_REF` | `1` rewrites each `.ref` from the all-Clang program. Needs the linker, `CPPGM_WINDOWS_CXX` and a way to run |

Each run test links urc's two halves at `-O0` and at `-O2`, runs the program and
compares its output and exit status with the expected ones. With
`CPPGM_WINDOWS_CXX` it also links each urc half against Clang's other half, in
both directions.

The Clang halves of the intrinsic tests include `<intrin.h>`, and the caller
half of [`100-unwind-walk.t`](tests/frames/100-unwind-walk.t) includes the
Windows SDK headers and is built by Clang only. Pairing therefore needs an
environment where Clang finds the MSVC and SDK headers. Without
`CPPGM_WINDOWS_CXX` the unwind test compiles its urc half and stops. The urc
halves need no system headers.

Use `make -C x86_64-windows check TEST=tests/abi/100-class-results.t` in a
staged tree to work on one fixture. Where `make` is missing, as in a plain Git
Bash, run the checker from this directory:

```sh
perl ../scripts/check_x86_64_windows.pl /path/to/urc tests/abi/100-class-results.t
```

On a Windows host, one script links and runs every check, several at once. It
finds the installed LLVM (or `LLVM_BIN`), MSVC and Windows SDK and sets the
variables above that are not set. CI runs it on every push and pull request:

```sh
python validation/suite/scripts/run_x86_64_windows.py /path/to/urc.exe
```

## Add a test

Put these files in `tests/<area>/`:

1. `NNN-name.t`, the source. Start with a comment that says what it covers. Put
   the callee half under `#ifdef CALLEE` and the caller half, with `main`, in
   the `#else` branch. Print every value that is checked. Declare what you call
   instead of including system headers.
2. `NNN-name.x86_64-windows-expect`, a JSON object. `{}` is enough for a C++20
   program that exits with 0.
3. `NNN-name.ref`, the program's output. Create it by running the checker with
   `CPPGM_WINDOWS_UPDATE_REF=1`, then read it.

No list of tests needs to change. The expectation accepts these keys:

| Key | Meaning |
| --- | --- |
| `language` | `"c"` for C. The default is C++20 |
| `flags` | Extra urc arguments. Run tests start with `-fms-extensions -fno-exceptions -fno-rtti`, and a later flag such as `-frtti` or `-fexceptions` overrides |
| `peer_flags` | Extra arguments for the Clang halves |
| `exit` | Expected exit status, 0 by default |
| `run` | `false` to compile only |
| `cpu` | A feature the program needs beyond x86-64, such as `avx512`. Without it the program prints `no <feature>` before running any such instruction, and the run counts as skipped |
| `caller` | `"clang"` if only Clang can build the caller half |
| `lacks` | Texts that urc's objects must not hold, such as the name of a symbol or a section that is not needed |
| `precompiled` | A header that both halves include first. On Windows the halves are also compiled with it saved by `-x c++-header`, which has to lead to the same objects |
| `steps` | A list of commands and checks, run in place of the halves (see below) |
| `host` | `"windows"` skips the fixture on other hosts |
| `refuse` | The source must fail to compile with exit status 1 and an error that contains this text. Refusal tests end in `-bad` and have no `.ref` |

### Steps

A fixture with `steps` tests what one compile cannot show: saved headers, driver
options, response and dependency files, and equal or different bytes. Its `.t`
holds only the comment. The files of the folder `NNN-name.d/` are copied to a
temporary folder, and the steps run there in order. Each step is one of:

| Step | Meaning |
| --- | --- |
| `{"urc": [...]}` | Runs the compiler. `status` (0), `says` and `silent` (texts the output must and must not hold), `env`, `in` (folder to run in), `program` (a copy made by an earlier step) |
| `{"write": f, "text": t}`, `{"append": f, "text": t}` | Writes a file. `$here` in the text of `write` is the full path of the folder |
| `{"copy": [from, to]}` | Copies a file; `"$urc"` names the compiler |
| `{"folder": f}`, `{"remove": f}` | Makes a folder, removes a file |
| `{"cut": [f, bytes]}` | Truncates a file |
| `{"redate": f}` | Moves a file's date back an hour |
| `{"same": [a, b]}`, `{"differ": [a, b]}` | Compares two files |
| `{"holds": [f, text, ...]}`, `{"lacks": [f, text, ...]}` | The file holds all, or none, of the texts |
| `{"absent": f}` | There is no such file |
