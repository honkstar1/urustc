# Compiling and running programs of well-known crates

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.71× |
| Compiling at `-O3` | 2.05× |
| Generated code at `-O3` | 1.01× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `9233eccba` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.725× | 1.708× | -1.0% |
| Compiling at `-O3` | 2.046× | 2.055× | +0.4% |
| Generated code at `-O3` | 1.003× | 1.015× | +1.2% |
| Standard library, CPU s | 36.2 | 35.5 | -1.9% |
| arc-rc arc_deref_slice, CPU ms | 0.2 | 0.1 | -34.3% |
| arc-rc rc_decrement, CPU ms | 0.3 | 0.2 | -30.0% |
| arc-rc rc_deref_slice, CPU ms | 0.2 | 0.3 | +31.1% |
| `-O3` compile css, CPU s | 48.0 | 36.4 | -24.1% |
| hashmap hashmap_find_misses_1m, CPU ms | 5.3 | 4.6 | -12.7% |
| parsing nom-json, CPU ms | 125.6 | 110.6 | -12.0% |
| text-search regex-search-1, CPU ms | 4.1 | 3.7 | -10.1% |

52 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.13 | 0.21 | 0.63 | 0.4 | 0.5 |
| bufreader | 4 | 0.28 | 0.40 | 0.70 | 0.5 | 0.6 |
| compression | 12 | 2.31 | 3.83 | 0.60 | 2.2 | 3.3 |
| css | 102 | 21.43 | 47.52 | 0.45 | 12.2 | 23.1 |
| fmt | 2 | 0.13 | 0.17 | 0.75 | 0.3 | 0.4 |
| hashmap | 11 | 0.71 | 1.17 | 0.60 | 0.8 | 1.1 |
| nbody | 2 | 0.13 | 0.18 | 0.72 | 0.3 | 0.4 |
| nes | 9 | 0.54 | 0.94 | 0.58 | 0.8 | 1.1 |
| parsing | 5 | 0.66 | 1.49 | 0.45 | 0.8 | 1.5 |
| raytracer | 9 | 0.70 | 1.07 | 0.65 | 3.0 | 3.1 |
| svg | 63 | 8.96 | 18.54 | 0.48 | 5.1 | 6.6 |
| text-search | 13 | 2.79 | 5.49 | 0.51 | 2.0 | 3.2 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.28 | 0.59 | 0.47 | 0.6 | 0.9 |
| bufreader | 4 | 0.47 | 0.79 | 0.60 | 0.7 | 0.9 |
| compression | 12 | 6.32 | 16.26 | 0.39 | 5.1 | 12.2 |
| css | 102 | 36.41 | 93.13 | 0.39 | 24.1 | 60.9 |
| fmt | 2 | 0.21 | 0.37 | 0.56 | 0.4 | 0.6 |
| hashmap | 11 | 0.85 | 1.60 | 0.53 | 0.9 | 1.4 |
| nbody | 2 | 0.22 | 0.41 | 0.53 | 0.4 | 0.6 |
| nes | 9 | 0.98 | 1.79 | 0.55 | 1.3 | 1.7 |
| parsing | 5 | 1.18 | 2.74 | 0.43 | 1.2 | 2.4 |
| raytracer | 9 | 0.80 | 1.37 | 0.59 | 3.0 | 3.3 |
| svg | 63 | 21.58 | 51.32 | 0.42 | 8.7 | 15.8 |
| text-search | 13 | 8.00 | 17.72 | 0.45 | 4.6 | 8.7 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.03× | 0 | 16 |
| bufreader | 1.01× | 1 | 0 |
| compression | 0.96× | 2 | 0 |
| css | 1.06× | 0 | 1 |
| fmt | 1.01× | 2 | 0 |
| hashmap | 0.99× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 1.02× | 0 | 1 |
| parsing | 1.47× | 0 | 1 |
| raytracer | 1.02× | 0 | 1 |
| svg | 1.00× | 1 | 1 |
| text-search | 0.99× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.81 | 6.07 | 0.96 | unverified |
| arc-rc: arc_alloc_slice | 218.90 | 219.56 | 1.00 | unverified |
| arc-rc: arc_decrement | 1.13 | 1.13 | 0.99 | unverified |
| arc-rc: arc_deref | 0.07 | 0.14 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.78 | 2.74 | 1.01 | unverified |
| arc-rc: arc_drop | 6.11 | 5.71 | 1.07 | unverified |
| arc-rc: arc_increment | 1.18 | 1.17 | 1.01 | unverified |
| arc-rc: rc_alloc | 5.79 | 5.85 | 0.99 | unverified |
| arc-rc: rc_alloc_slice | 218.26 | 218.47 | 1.00 | unverified |
| arc-rc: rc_decrement | 0.19 | 0.18 | 1.04 | unverified |
| arc-rc: rc_deref | 0.07 | 0.14 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.27 | 0.14 | 1.99 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.25 | 1.12 | 1.11 | unverified |
| arc-rc: rc_drop | 6.03 | 5.66 | 1.07 | unverified |
| arc-rc: rc_increment | 0.69 | 0.70 | 1.00 | unverified |
| bufreader: bufreader_snappy | 83.95 | 84.57 | 0.99 | verified |
| compression: brotli-compress | 557.40 | 538.48 | 1.04 | verified |
| compression: brotli-decompress | 275.73 | 262.57 | 1.05 | verified |
| css: css-parse-fb | 188.37 | 199.60 | 0.94 | unverified |
| fmt: fmt-debug-derive | 154.11 | 158.29 | 0.97 | verified |
| fmt: fmt-write-str | 309.92 | 305.76 | 1.01 | verified |
| hashmap: hashmap_find_1m | 27.56 | 29.01 | 0.95 | unverified |
| hashmap: hashmap_find_misses_1m | 4.62 | 4.55 | 1.02 | unverified |
| hashmap: hashmap_insert_1m | 45.78 | 44.84 | 1.02 | unverified |
| hashmap: hashmap_iterate_1m | 1.69 | 1.56 | 1.08 | verified |
| hashmap: hashmap_remove_1m | 33.58 | 33.67 | 1.00 | unverified |
| nbody: nbody_5k | 1,348.40 | 1,004.58 | 1.34 | unverified |
| nes: pinky-nes15 | 227.46 | 232.34 | 0.98 | unverified |
| parsing: nom-json | 110.56 | 163.06 | 0.68 | unverified |
| raytracer: raytracer | 611.29 | 626.22 | 0.98 | unverified |
| svg: svg-parse-1 | 434.46 | 411.23 | 1.06 | unverified |
| svg: svg-render-1 | 130.84 | 137.65 | 0.95 | verified |
| text-search: regex-capture-1 | 1.64 | 1.51 | 1.08 | verified |
| text-search: regex-search-1 | 3.72 | 3.96 | 0.94 | verified |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784) · [Results](results.json)
