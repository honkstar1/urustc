# Compiling and running programs of well-known crates

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 7763 64-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.63× |
| Compiling at `-O3` | 1.98× |
| Generated code at `-O3` | 1.02× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.597× | 1.627× | +1.9% |
| Compiling at `-O3` | 1.923× | 1.982× | +3.1% |
| Generated code at `-O3` | 1.002× | 1.019× | +1.7% |
| Standard library, CPU s | 48.0 | 45.3 | -5.7% |
| `-O0` compile nbody, CPU s | 0.2 | 0.2 | -12.4% |
| `-O0` compile nes, CPU s | 0.8 | 0.7 | -15.1% |
| arc-rc arc_deref_slice, CPU ms | 0.2 | 0.3 | +26.7% |
| arc-rc arc_drop, CPU ms | 7.4 | 6.7 | -10.4% |
| arc-rc rc_decrement, CPU ms | 0.4 | 0.3 | -40.4% |
| arc-rc rc_deref_slice, CPU ms | 0.2 | 0.2 | -35.6% |
| `-O3` compile css, CPU s | 59.5 | 46.4 | -22.1% |
| hashmap hashmap_find_1m, CPU ms | 28.9 | 23.7 | -17.9% |
| hashmap hashmap_insert_1m, CPU ms | 57.7 | 50.0 | -13.3% |
| hashmap hashmap_remove_1m, CPU ms | 43.6 | 34.5 | -21.0% |

49 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.17 | 0.25 | 0.68 | 0.5 | 0.6 |
| bufreader | 4 | 0.34 | 0.46 | 0.74 | 0.6 | 0.7 |
| compression | 12 | 2.87 | 4.61 | 0.62 | 2.7 | 3.9 |
| css | 102 | 28.00 | 58.78 | 0.48 | 15.4 | 27.6 |
| fmt | 2 | 0.15 | 0.19 | 0.80 | 0.4 | 0.4 |
| hashmap | 11 | 0.92 | 1.44 | 0.64 | 1.0 | 1.2 |
| nbody | 2 | 0.15 | 0.21 | 0.73 | 0.4 | 0.5 |
| nes | 9 | 0.67 | 1.12 | 0.60 | 1.0 | 1.3 |
| parsing | 5 | 0.83 | 1.78 | 0.47 | 1.0 | 1.8 |
| raytracer | 9 | 0.90 | 1.28 | 0.70 | 3.7 | 3.7 |
| svg | 63 | 11.70 | 23.40 | 0.50 | 6.4 | 8.2 |
| text-search | 13 | 3.51 | 6.62 | 0.53 | 2.5 | 3.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.35 | 0.70 | 0.49 | 0.7 | 1.0 |
| bufreader | 4 | 0.59 | 0.93 | 0.63 | 0.8 | 1.1 |
| compression | 12 | 7.75 | 19.74 | 0.39 | 6.3 | 14.5 |
| css | 102 | 46.35 | 115.13 | 0.40 | 29.7 | 73.3 |
| fmt | 2 | 0.26 | 0.45 | 0.58 | 0.5 | 0.7 |
| hashmap | 11 | 1.11 | 1.96 | 0.57 | 1.1 | 1.6 |
| nbody | 2 | 0.27 | 0.50 | 0.53 | 0.5 | 0.8 |
| nes | 9 | 1.22 | 2.17 | 0.56 | 1.3 | 2.0 |
| parsing | 5 | 1.45 | 3.36 | 0.43 | 1.4 | 2.9 |
| raytracer | 9 | 1.05 | 1.67 | 0.63 | 3.8 | 4.0 |
| svg | 63 | 27.72 | 63.38 | 0.44 | 10.9 | 19.6 |
| text-search | 13 | 9.65 | 20.65 | 0.47 | 5.3 | 9.6 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.07× | 0 | 16 |
| bufreader | 1.02× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.06× | 0 | 1 |
| fmt | 1.00× | 2 | 0 |
| hashmap | 0.96× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 1.00× | 0 | 1 |
| parsing | 1.45× | 0 | 1 |
| raytracer | 1.08× | 0 | 1 |
| svg | 0.98× | 1 | 1 |
| text-search | 0.99× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 6.92 | 6.92 | 1.00 | unverified |
| arc-rc: arc_alloc_slice | 236.60 | 237.85 | 0.99 | unverified |
| arc-rc: arc_decrement | 1.32 | 1.30 | 1.01 | unverified |
| arc-rc: arc_deref | 0.08 | 0.15 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.31 | 0.15 | 1.99 | unverified |
| arc-rc: arc_downgrade_upgrade | 3.17 | 3.14 | 1.01 | unverified |
| arc-rc: arc_drop | 6.68 | 6.78 | 0.98 | unverified |
| arc-rc: arc_increment | 1.36 | 2.42 | 0.56 | unverified |
| arc-rc: rc_alloc | 6.91 | 6.91 | 1.00 | unverified |
| arc-rc: rc_alloc_slice | 239.98 | 238.73 | 1.01 | unverified |
| arc-rc: rc_decrement | 0.26 | 0.23 | 1.10 | unverified |
| arc-rc: rc_deref | 0.08 | 0.15 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.15 | 0.15 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.46 | 1.33 | 1.09 | unverified |
| arc-rc: rc_drop | 7.08 | 6.76 | 1.05 | unverified |
| arc-rc: rc_increment | 0.80 | 0.80 | 1.00 | unverified |
| bufreader: bufreader_snappy | 96.69 | 98.73 | 0.98 | verified |
| compression: brotli-compress | 649.44 | 647.86 | 1.00 | verified |
| compression: brotli-decompress | 330.96 | 327.77 | 1.01 | verified |
| css: css-parse-fb | 227.28 | 240.42 | 0.95 | unverified |
| fmt: fmt-debug-derive | 181.15 | 189.97 | 0.95 | verified |
| fmt: fmt-write-str | 379.21 | 363.75 | 1.04 | verified |
| hashmap: hashmap_find_1m | 23.69 | 23.44 | 1.01 | unverified |
| hashmap: hashmap_find_misses_1m | 6.18 | 6.02 | 1.03 | unverified |
| hashmap: hashmap_insert_1m | 50.03 | 48.30 | 1.04 | unverified |
| hashmap: hashmap_iterate_1m | 2.42 | 2.16 | 1.12 | verified |
| hashmap: hashmap_remove_1m | 34.48 | 34.37 | 1.00 | unverified |
| nbody: nbody_5k | 1,420.07 | 1,063.54 | 1.34 | unverified |
| nes: pinky-nes15 | 294.64 | 294.66 | 1.00 | unverified |
| parsing: nom-json | 135.71 | 196.56 | 0.69 | unverified |
| raytracer: raytracer | 719.04 | 779.80 | 0.92 | unverified |
| svg: svg-parse-1 | 526.82 | 512.93 | 1.03 | unverified |
| svg: svg-render-1 | 152.50 | 149.41 | 1.02 | verified |
| text-search: regex-capture-1 | 2.22 | 2.05 | 1.08 | verified |
| text-search: regex-search-1 | 5.43 | 5.71 | 0.95 | verified |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985) · [Results](results.json)
