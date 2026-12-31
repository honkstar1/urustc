# Compiling and running programs of well-known crates

Measured compiler: urustc at `4a37bb15d`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.60× |
| Compiling at `-O3` | 1.92× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `ec5ef690e` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.655× | 1.597× | -3.5% |
| Compiling at `-O3` | 1.936× | 1.923× | -0.7% |
| Generated code at `-O3` | 1.005× | 1.002× | -0.2% |
| Standard library, CPU s | 48.6 | 48.0 | -1.2% |
| `-O0` compile fmt, CPU s | 0.1 | 0.2 | +14.4% |
| `-O0` compile nbody, CPU s | 0.2 | 0.2 | +12.6% |
| arc-rc rc_decrement, CPU ms | 0.2 | 0.4 | +74.8% |
| hashmap hashmap_find_1m, CPU ms | 25.1 | 28.9 | +15.0% |
| hashmap hashmap_insert_1m, CPU ms | 51.8 | 57.7 | +11.3% |
| hashmap hashmap_remove_1m, CPU ms | 36.5 | 43.6 | +19.7% |

53 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.18 | 0.26 | 0.67 | 0.5 | 0.6 |
| bufreader | 4 | 0.38 | 0.49 | 0.77 | 0.6 | 0.7 |
| compression | 12 | 3.15 | 4.89 | 0.64 | 2.9 | 4.1 |
| css | 102 | 29.14 | 63.95 | 0.46 | 16.6 | 29.8 |
| fmt | 2 | 0.17 | 0.21 | 0.82 | 0.4 | 0.5 |
| hashmap | 11 | 0.95 | 1.51 | 0.63 | 1.0 | 1.3 |
| nbody | 2 | 0.18 | 0.23 | 0.77 | 0.4 | 0.5 |
| nes | 9 | 0.79 | 1.23 | 0.64 | 1.1 | 1.4 |
| parsing | 5 | 0.92 | 1.91 | 0.48 | 1.0 | 1.9 |
| raytracer | 9 | 0.94 | 1.37 | 0.69 | 3.9 | 3.9 |
| svg | 63 | 12.62 | 24.46 | 0.52 | 6.9 | 8.6 |
| text-search | 13 | 3.83 | 7.08 | 0.54 | 2.8 | 4.0 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.37 | 0.74 | 0.50 | 0.7 | 1.1 |
| bufreader | 4 | 0.60 | 1.03 | 0.59 | 0.8 | 1.2 |
| compression | 12 | 8.30 | 20.25 | 0.41 | 6.6 | 15.2 |
| css | 102 | 59.49 | 116.39 | 0.51 | 43.8 | 73.9 |
| fmt | 2 | 0.27 | 0.47 | 0.57 | 0.5 | 0.7 |
| hashmap | 11 | 1.15 | 2.00 | 0.58 | 1.2 | 1.7 |
| nbody | 2 | 0.26 | 0.51 | 0.52 | 0.5 | 0.8 |
| nes | 9 | 1.22 | 2.13 | 0.57 | 1.3 | 2.0 |
| parsing | 5 | 1.46 | 3.32 | 0.44 | 1.4 | 2.8 |
| raytracer | 9 | 1.12 | 1.68 | 0.66 | 3.8 | 4.1 |
| svg | 63 | 28.11 | 63.58 | 0.44 | 11.2 | 19.4 |
| text-search | 13 | 10.49 | 20.54 | 0.51 | 5.6 | 9.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.06× | 0 | 16 |
| bufreader | 1.01× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.10× | 0 | 1 |
| fmt | 1.01× | 2 | 0 |
| hashmap | 0.90× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 0.99× | 0 | 1 |
| parsing | 1.41× | 0 | 1 |
| raytracer | 1.01× | 0 | 1 |
| svg | 0.99× | 1 | 1 |
| text-search | 0.92× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 7.24 | 7.09 | 1.02 | unverified |
| arc-rc: arc_alloc_slice | 260.92 | 262.04 | 1.00 | unverified |
| arc-rc: arc_decrement | 1.34 | 1.32 | 1.01 | unverified |
| arc-rc: arc_deref | 0.08 | 0.17 | 0.49 | unverified |
| arc-rc: arc_deref_slice | 0.24 | 0.21 | 1.19 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.31 | 3.22 | 1.03 | unverified |
| arc-rc: arc_drop | 7.45 | 7.47 | 1.00 | unverified |
| arc-rc: arc_increment | 1.43 | 2.45 | 0.58 | unverified |
| arc-rc: rc_alloc | 7.13 | 7.18 | 0.99 | unverified |
| arc-rc: rc_alloc_slice | 263.68 | 266.47 | 0.99 | unverified |
| arc-rc: rc_decrement | 0.43 | 0.28 | 1.54 | unverified |
| arc-rc: rc_deref | 0.08 | 0.16 | 0.49 | unverified |
| arc-rc: rc_deref_slice | 0.24 | 0.17 | 1.39 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.59 | 1.36 | 1.17 | unverified |
| arc-rc: rc_drop | 7.30 | 7.65 | 0.95 | unverified |
| arc-rc: rc_increment | 0.81 | 0.82 | 0.98 | unverified |
| bufreader: bufreader_snappy | 102.06 | 102.64 | 0.99 | verified |
| compression: brotli-compress | 667.18 | 652.60 | 1.02 | verified |
| compression: brotli-decompress | 349.09 | 349.26 | 1.00 | verified |
| css: css-parse-fb | 217.61 | 239.73 | 0.91 | unverified |
| fmt: fmt-debug-derive | 187.62 | 198.72 | 0.94 | verified |
| fmt: fmt-write-str | 389.19 | 375.54 | 1.04 | verified |
| hashmap: hashmap_find_1m | 28.86 | 25.88 | 1.12 | unverified |
| hashmap: hashmap_find_misses_1m | 6.36 | 6.10 | 1.04 | unverified |
| hashmap: hashmap_insert_1m | 57.69 | 52.03 | 1.11 | unverified |
| hashmap: hashmap_iterate_1m | 2.67 | 2.50 | 1.07 | verified |
| hashmap: hashmap_remove_1m | 43.65 | 36.25 | 1.20 | unverified |
| nbody: nbody_5k | 1,420.48 | 1,062.75 | 1.34 | unverified |
| nes: pinky-nes15 | 296.50 | 294.96 | 1.01 | unverified |
| parsing: nom-json | 139.48 | 197.20 | 0.71 | unverified |
| raytracer: raytracer | 771.01 | 780.07 | 0.99 | unverified |
| svg: svg-parse-1 | 541.47 | 533.26 | 1.02 | unverified |
| svg: svg-render-1 | 154.32 | 152.82 | 1.01 | verified |
| text-search: regex-capture-1 | 2.31 | 2.03 | 1.14 | verified |
| text-search: regex-search-1 | 5.91 | 5.73 | 1.03 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52942221194) · [Results](results.json)
