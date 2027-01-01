#!/bin/bash
# build.sh TRAINING OUT: urc with fat LTO and a profile, for a Windows host.
#
# TRAINING is a command that compiles typical sources. It is run once with the
# instrumented urc as its last argument; it can run copies of it side by side.
# The result is OUT/urc.exe.
#
# LLVM_BIN names the directory of clang, llvm-profdata and clang's profile
# runtime, of rustc's LLVM major version. TOOLCHAIN (1.101.0), JOBS and
# CPPGM_BUILD_HOST_CXX are optional.
#
# The windows-gnu toolchain has no profiler runtime. The instrumented build
# links clang's with profile-shim.c instead, which needs -Zno-profiler-runtime
# and so RUSTC_BOOTSTRAP. The final build uses stable options only.
set -euo pipefail
training=${1:?usage: build.sh TRAINING OUT}
mkdir -p "${2:?usage: build.sh TRAINING OUT}"
# rustc and clang are Windows programs: give them drive paths.
here=$(cygpath -m "$(cd "$(dirname "$0")" && pwd)")
out=$(cygpath -m "$(cd "$2" && pwd)")
toolchain=${TOOLCHAIN:-1.101.0}-x86_64-pc-windows-gnu
triple=x86_64-pc-windows-gnu
llvm=${LLVM_BIN:?set LLVM_BIN to the directory of clang and llvm-profdata}
resources=$("$llvm/clang.exe" --target=x86_64-pc-windows-msvc -print-resource-dir | tr -d '\r' | tr '\\' '/')
runtime=$resources/lib/windows/clang_rt.profile-x86_64.lib
[ -f "$runtime" ] || { echo "no profile runtime: $runtime" >&2; exit 1; }
export CPPGM_BUILD_HOST_CXX="${CPPGM_BUILD_HOST_CXX:-$llvm/clang++.exe --target=x86_64-pc-windows-msvc}"
export CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1

build() { # STAGE RUSTFLAGS
  (cd "$here/../.." && RUSTFLAGS="$2" cargo "+$toolchain" build --locked --release -p urc-c-api \
    --no-default-features --features cpp --bins --target $triple --target-dir "$out/$1" ${JOBS:+-j "$JOBS"})
}

rm -rf "${out:?}/raw"
mkdir "$out/raw"
"$llvm/clang.exe" --target=x86_64-w64-windows-gnu -ffreestanding -fno-stack-protector -O2 \
  -c "$here/profile-shim.c" -o "$out/profile-shim.o"
flags="-Cprofile-generate=$out/raw -Zno-profiler-runtime"
for argument in "$runtime" "$out/profile-shim.o" -lmingwex -lmsvcrt -lgcc -lkernel32 \
  -Wl,--allow-multiple-definition -Wl,--defsym=__chkstk=___chkstk_ms \
  -Wl,--defsym=__llvm_profile_counter_bias=__llvm_profile_counter_bias_default \
  -Wl,--defsym=__llvm_profile_bitmap_bias=__llvm_profile_bitmap_bias_default; do
  flags="$flags -Clink-arg=$argument"
done
RUSTC_BOOTSTRAP=1 build generate "$flags"
$training "$out/generate/$triple/release/urc.exe"
ls "$out"/raw/*.profraw > /dev/null 2>&1 || { echo "training wrote no profile" >&2; exit 1; }
"$llvm/llvm-profdata.exe" merge -o "$out/urc.profdata" "$out"/raw/*.profraw
build use "-Cprofile-use=$out/urc.profdata"
cp "$out/use/$triple/release/urc.exe" "$out/urc.exe"
echo "built $out/urc.exe"
