# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `f24d6f61b`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.46× |
| Compiling at `-O3` | 1.62× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.445× | 1.459× | +1.0% |
| Compiling at `-O3` | 1.622× | 1.622× | +0.0% |
| Generated code at `-O3` | 1.032× | 1.031× | -0.1% |
| Standard library, CPU s | 0.0 | 0.0 | -4.5% |
| arc-rc arc_increment, CPU ms | 1.4 | 1.6 | +11.1% |
| `-O3` compile css, CPU s | 64.6 | 55.8 | -13.5% |

57 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.22 | 0.25 | 0.88 | 0.6 | 0.7 |
| bufreader | 4 | 0.47 | 0.51 | 0.93 | 0.8 | 0.8 |
| compression | 12 | 3.16 | 5.21 | 0.61 | 3.0 | 4.4 |
| css | 101 | 31.49 | 61.34 | 0.51 | 16.7 | 29.3 |
| fmt | 2 | 0.21 | 0.19 | 1.05 | 0.5 | 0.5 |
| hashmap | 11 | 1.01 | 1.50 | 0.67 | 1.2 | 1.3 |
| nbody | 2 | 0.20 | 0.22 | 0.95 | 0.5 | 0.5 |
| nes | 9 | 0.70 | 1.25 | 0.56 | 1.1 | 1.4 |
| parsing | 5 | 0.84 | 1.79 | 0.47 | 1.1 | 1.9 |
| raytracer | 9 | 1.01 | 1.02 | 0.99 | 3.4 | 3.3 |
| svg | 60 | 11.16 | 25.04 | 0.45 | 6.6 | 8.6 |
| text-search | 13 | 3.73 | 6.88 | 0.54 | 2.8 | 4.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.39 | 0.61 | 0.65 | 0.8 | 1.0 |
| bufreader | 4 | 0.71 | 0.89 | 0.79 | 1.0 | 1.2 |
| compression | 12 | 7.86 | 16.49 | 0.48 | 6.5 | 12.8 |
| css | 101 | 55.84 | 104.52 | 0.53 | 37.3 | 65.3 |
| fmt | 2 | 0.31 | 0.39 | 0.81 | 0.6 | 0.7 |
| hashmap | 11 | 1.16 | 1.89 | 0.62 | 1.3 | 1.7 |
| nbody | 2 | 0.32 | 0.43 | 0.75 | 0.6 | 0.7 |
| nes | 9 | 1.16 | 2.01 | 0.58 | 1.4 | 2.0 |
| parsing | 5 | 1.40 | 3.06 | 0.46 | 1.5 | 3.0 |
| raytracer | 9 | 1.14 | 1.29 | 0.89 | 3.5 | 3.5 |
| svg | 60 | 25.93 | 55.61 | 0.47 | 11.0 | 17.9 |
| text-search | 13 | 9.35 | 16.70 | 0.56 | 5.5 | 9.0 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.31× | 0 | 16 |
| bufreader | 0.95× | 1 | 0 |
| compression | 1.00× | 2 | 0 |
| css | 1.20× | 0 | 1 |
| fmt | 1.07× | 2 | 0 |
| hashmap | 0.87× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.05× | 0 | 1 |
| parsing | 1.22× | 0 | 1 |
| raytracer | 0.91× | 0 | 1 |
| svg | 0.97× | 1 | 1 |
| text-search | 0.93× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.91 | 6.83 | 0.87 | unverified |
| arc-rc: arc_alloc_slice | 36.77 | 38.97 | 0.94 | unverified |
| arc-rc: arc_decrement | 0.31 | 0.47 | 0.66 | unverified |
| arc-rc: arc_deref | 0.02 | 0.04 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.15 | 0.15 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.40 | 2.55 | 0.94 | unverified |
| arc-rc: arc_drop | 7.78 | 8.28 | 0.94 | unverified |
| arc-rc: arc_increment | 1.59 | 1.37 | 1.16 | unverified |
| arc-rc: rc_alloc | 5.86 | 6.75 | 0.87 | unverified |
| arc-rc: rc_alloc_slice | 37.14 | 39.10 | 0.95 | unverified |
| arc-rc: rc_decrement | 0.47 | 0.47 | 1.01 | unverified |
| arc-rc: rc_deref | 0.04 | 0.08 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.15 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.32 | 2.53 | 0.92 | unverified |
| arc-rc: rc_drop | 7.78 | 8.37 | 0.93 | unverified |
| arc-rc: rc_increment | 1.52 | 1.38 | 1.11 | unverified |
| bufreader: bufreader_snappy | 101.27 | 96.06 | 1.05 | verified |
| compression: brotli-compress | 926.94 | 905.25 | 1.02 | verified |
| compression: brotli-decompress | 290.08 | 294.11 | 0.99 | verified |
| css: css-parse-fb | 251.28 | 302.21 | 0.83 | unverified |
| fmt: fmt-debug-derive | 336.33 | 378.42 | 0.89 | verified |
| fmt: fmt-write-str | 635.89 | 646.11 | 0.98 | verified |
| hashmap: hashmap_find_1m | 47.23 | 40.38 | 1.17 | unverified |
| hashmap: hashmap_find_misses_1m | 36.56 | 34.93 | 1.05 | unverified |
| hashmap: hashmap_insert_1m | 18.34 | 17.22 | 1.07 | unverified |
| hashmap: hashmap_iterate_1m | 3.47 | 3.02 | 1.15 | verified |
| hashmap: hashmap_remove_1m | 77.86 | 57.45 | 1.36 | unverified |
| nbody: nbody_5k | 1,421.12 | 1,422.20 | 1.00 | unverified |
| nes: pinky-nes15 | 473.71 | 495.17 | 0.96 | unverified |
| parsing: nom-json | 236.55 | 288.53 | 0.82 | unverified |
| raytracer: raytracer | 1,430.41 | 1,303.75 | 1.10 | unverified |
| svg: svg-parse-1 | 825.37 | 851.66 | 0.97 | unverified |
| svg: svg-render-1 | 327.26 | 296.05 | 1.11 | verified |
| text-search: regex-capture-1 | 29.72 | 24.11 | 1.23 | verified |
| text-search: regex-search-1 | 13.66 | 14.64 | 0.93 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52977589836) · [Results](results.json)
