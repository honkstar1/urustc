# Compiling and running programs of well-known crates

Measured compiler: urustc at `9233eccba`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.72× |
| Compiling at `-O3` | 2.05× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `b694319b6` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.684× | 1.725× | +2.4% |
| Compiling at `-O3` | 2.008× | 2.046× | +1.9% |
| Generated code at `-O3` | 1.005× | 1.003× | -0.2% |
| Standard library, CPU s | 36.4 | 36.2 | -0.4% |
| arc-rc arc_deref_slice, CPU ms | 0.1 | 0.2 | +52.2% |
| arc-rc rc_decrement, CPU ms | 0.2 | 0.3 | +42.8% |
| arc-rc rc_deref_slice, CPU ms | 0.3 | 0.2 | -23.7% |
| `-O3` compile parsing, CPU s | 1.1 | 1.2 | +11.0% |
| parsing nom-json, CPU ms | 111.3 | 125.6 | +12.9% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.14 | 0.22 | 0.66 | 0.4 | 0.5 |
| bufreader | 4 | 0.28 | 0.42 | 0.67 | 0.5 | 0.6 |
| compression | 12 | 2.40 | 4.18 | 0.58 | 2.3 | 3.5 |
| css | 102 | 21.67 | 49.38 | 0.44 | 12.8 | 23.7 |
| fmt | 2 | 0.13 | 0.17 | 0.79 | 0.3 | 0.4 |
| hashmap | 11 | 0.71 | 1.21 | 0.59 | 0.8 | 1.1 |
| nbody | 2 | 0.13 | 0.18 | 0.72 | 0.3 | 0.4 |
| nes | 9 | 0.56 | 0.97 | 0.57 | 0.8 | 1.1 |
| parsing | 5 | 0.69 | 1.54 | 0.45 | 0.8 | 1.6 |
| raytracer | 9 | 0.70 | 1.11 | 0.63 | 2.9 | 3.1 |
| svg | 63 | 9.09 | 19.16 | 0.47 | 5.3 | 6.7 |
| text-search | 13 | 2.87 | 5.64 | 0.51 | 2.1 | 3.3 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.29 | 0.61 | 0.47 | 0.6 | 0.9 |
| bufreader | 4 | 0.47 | 0.84 | 0.56 | 0.7 | 1.0 |
| compression | 12 | 6.57 | 17.35 | 0.38 | 5.4 | 13.1 |
| css | 102 | 47.97 | 97.15 | 0.49 | 36.0 | 63.6 |
| fmt | 2 | 0.21 | 0.39 | 0.54 | 0.4 | 0.6 |
| hashmap | 11 | 0.87 | 1.67 | 0.52 | 1.0 | 1.4 |
| nbody | 2 | 0.22 | 0.43 | 0.50 | 0.4 | 0.6 |
| nes | 9 | 0.97 | 1.82 | 0.53 | 1.1 | 1.7 |
| parsing | 5 | 1.23 | 2.94 | 0.42 | 1.2 | 2.6 |
| raytracer | 9 | 0.86 | 1.44 | 0.60 | 3.2 | 3.3 |
| svg | 63 | 21.75 | 52.05 | 0.42 | 8.9 | 16.0 |
| text-search | 13 | 7.93 | 16.62 | 0.48 | 4.5 | 7.9 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.01× | 0 | 16 |
| bufreader | 1.02× | 1 | 0 |
| compression | 0.97× | 2 | 0 |
| css | 1.12× | 0 | 1 |
| fmt | 1.02× | 2 | 0 |
| hashmap | 0.99× | 1 | 4 |
| nbody | 0.74× | 0 | 1 |
| nes | 1.06× | 0 | 1 |
| parsing | 1.30× | 0 | 1 |
| raytracer | 0.98× | 0 | 1 |
| svg | 0.99× | 1 | 1 |
| text-search | 0.94× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 5.73 | 5.96 | 0.96 | unverified |
| arc-rc: arc_alloc_slice | 217.32 | 219.01 | 0.99 | unverified |
| arc-rc: arc_decrement | 1.15 | 1.14 | 1.01 | unverified |
| arc-rc: arc_deref | 0.07 | 0.14 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.21 | 0.14 | 1.52 | unverified |
| arc-rc: arc_downgrade_upgrade | 2.78 | 2.73 | 1.02 | unverified |
| arc-rc: arc_drop | 5.95 | 6.06 | 0.98 | unverified |
| arc-rc: arc_increment | 1.18 | 1.18 | 1.00 | unverified |
| arc-rc: rc_alloc | 5.37 | 5.83 | 0.92 | unverified |
| arc-rc: rc_alloc_slice | 217.26 | 218.53 | 0.99 | unverified |
| arc-rc: rc_decrement | 0.27 | 0.18 | 1.53 | unverified |
| arc-rc: rc_deref | 0.07 | 0.14 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.21 | 0.14 | 1.52 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.25 | 1.12 | 1.12 | unverified |
| arc-rc: rc_drop | 5.97 | 5.95 | 1.00 | unverified |
| arc-rc: rc_increment | 0.69 | 0.69 | 1.00 | unverified |
| bufreader: bufreader_snappy | 81.90 | 83.20 | 0.98 | verified |
| compression: brotli-compress | 594.93 | 590.01 | 1.01 | verified |
| compression: brotli-decompress | 277.06 | 263.11 | 1.05 | verified |
| css: css-parse-fb | 180.61 | 201.73 | 0.90 | unverified |
| fmt: fmt-debug-derive | 151.79 | 156.44 | 0.97 | verified |
| fmt: fmt-write-str | 313.22 | 313.90 | 1.00 | verified |
| hashmap: hashmap_find_1m | 27.93 | 30.06 | 0.93 | unverified |
| hashmap: hashmap_find_misses_1m | 5.30 | 5.13 | 1.03 | unverified |
| hashmap: hashmap_insert_1m | 46.35 | 45.98 | 1.01 | unverified |
| hashmap: hashmap_iterate_1m | 1.69 | 1.59 | 1.06 | verified |
| hashmap: hashmap_remove_1m | 35.29 | 35.11 | 1.01 | unverified |
| nbody: nbody_5k | 1,348.72 | 995.80 | 1.35 | unverified |
| nes: pinky-nes15 | 222.87 | 237.10 | 0.94 | unverified |
| parsing: nom-json | 125.61 | 162.72 | 0.77 | unverified |
| raytracer: raytracer | 624.26 | 610.50 | 1.02 | unverified |
| svg: svg-parse-1 | 429.14 | 406.82 | 1.05 | unverified |
| svg: svg-render-1 | 129.86 | 135.12 | 0.96 | verified |
| text-search: regex-capture-1 | 1.69 | 1.50 | 1.12 | verified |
| text-search: regex-search-1 | 4.14 | 4.09 | 1.01 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52910826791) · [Results](results.json)
