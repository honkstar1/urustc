# Compiling and running programs of well-known crates

Measured compiler: urustc at `f24d6f61b`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V45 96-Core Processor. Jobs: 4.

Both compilers use `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.71× |
| Compiling at `-O3` | 2.13× |
| Generated code at `-O3` | 1.00× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `4a37bb15d` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.12 | 0.18 | 0.70 | 0.4 | 0.4 |
| bufreader | 4 | 0.24 | 0.36 | 0.68 | 0.4 | 0.5 |
| compression | 12 | 2.00 | 3.32 | 0.60 | 1.9 | 2.8 |
| css | 102 | 17.60 | 39.05 | 0.45 | 10.5 | 19.1 |
| fmt | 2 | 0.11 | 0.14 | 0.76 | 0.3 | 0.3 |
| hashmap | 11 | 0.58 | 0.99 | 0.58 | 0.7 | 0.9 |
| nbody | 2 | 0.12 | 0.16 | 0.73 | 0.3 | 0.3 |
| nes | 9 | 0.44 | 0.85 | 0.52 | 0.7 | 1.0 |
| parsing | 5 | 0.59 | 1.22 | 0.48 | 0.7 | 1.3 |
| raytracer | 9 | 0.60 | 0.92 | 0.66 | 2.4 | 2.5 |
| svg | 63 | 7.50 | 15.78 | 0.48 | 4.4 | 5.6 |
| text-search | 13 | 2.35 | 4.70 | 0.50 | 1.8 | 2.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.23 | 0.52 | 0.45 | 0.5 | 0.8 |
| bufreader | 4 | 0.39 | 0.70 | 0.55 | 0.6 | 0.8 |
| compression | 12 | 5.28 | 14.27 | 0.37 | 4.3 | 10.8 |
| css | 102 | 35.85 | 79.79 | 0.45 | 26.6 | 52.5 |
| fmt | 2 | 0.18 | 0.33 | 0.54 | 0.4 | 0.5 |
| hashmap | 11 | 0.75 | 1.45 | 0.52 | 0.8 | 1.2 |
| nbody | 2 | 0.20 | 0.40 | 0.50 | 0.4 | 0.6 |
| nes | 9 | 0.85 | 1.69 | 0.50 | 1.0 | 1.6 |
| parsing | 5 | 1.01 | 2.58 | 0.39 | 1.0 | 2.2 |
| raytracer | 9 | 0.75 | 1.38 | 0.54 | 2.6 | 2.9 |
| svg | 63 | 19.06 | 45.34 | 0.42 | 7.9 | 14.1 |
| text-search | 13 | 6.99 | 15.39 | 0.45 | 3.9 | 7.1 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.09× | 0 | 16 |
| bufreader | 0.99× | 1 | 0 |
| compression | 0.98× | 2 | 0 |
| css | 1.08× | 0 | 1 |
| fmt | 0.99× | 2 | 0 |
| hashmap | 0.97× | 1 | 4 |
| nbody | 0.75× | 0 | 1 |
| nes | 1.02× | 0 | 1 |
| parsing | 1.44× | 0 | 1 |
| raytracer | 0.98× | 0 | 1 |
| svg | 1.01× | 1 | 1 |
| text-search | 0.88× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.52 | 3.66 | 0.96 | unverified |
| arc-rc: arc_alloc_slice | 170.19 | 175.30 | 0.97 | unverified |
| arc-rc: arc_decrement | 2.34 | 2.36 | 0.99 | unverified |
| arc-rc: arc_deref | 0.06 | 0.12 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.12 | 0.12 | 0.99 | unverified |
| arc-rc: arc_downgrade_upgrade | 5.38 | 5.07 | 1.06 | unverified |
| arc-rc: arc_drop | 7.28 | 7.33 | 0.99 | unverified |
| arc-rc: arc_increment | 2.68 | 2.61 | 1.03 | unverified |
| arc-rc: rc_alloc | 3.40 | 3.62 | 0.94 | unverified |
| arc-rc: rc_alloc_slice | 169.66 | 177.11 | 0.96 | unverified |
| arc-rc: rc_decrement | 0.14 | 0.12 | 1.13 | unverified |
| arc-rc: rc_deref | 0.06 | 0.12 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.12 | 0.12 | 1.00 | unverified |
| arc-rc: rc_downgrade_upgrade | 0.67 | 0.62 | 1.09 | unverified |
| arc-rc: rc_drop | 3.88 | 3.62 | 1.07 | unverified |
| arc-rc: rc_increment | 0.33 | 0.39 | 0.84 | unverified |
| bufreader: bufreader_snappy | 62.69 | 62.12 | 1.01 | verified |
| compression: brotli-compress | 437.12 | 433.61 | 1.01 | verified |
| compression: brotli-decompress | 207.29 | 201.75 | 1.03 | verified |
| css: css-parse-fb | 140.98 | 151.99 | 0.93 | unverified |
| fmt: fmt-debug-derive | 101.59 | 104.71 | 0.97 | verified |
| fmt: fmt-write-str | 225.46 | 213.26 | 1.06 | verified |
| hashmap: hashmap_find_1m | 30.19 | 25.90 | 1.17 | unverified |
| hashmap: hashmap_find_misses_1m | 3.04 | 3.10 | 0.98 | unverified |
| hashmap: hashmap_insert_1m | 39.56 | 40.10 | 0.99 | unverified |
| hashmap: hashmap_iterate_1m | 1.36 | 1.32 | 1.03 | verified |
| hashmap: hashmap_remove_1m | 39.24 | 39.50 | 0.99 | unverified |
| nbody: nbody_5k | 935.43 | 698.65 | 1.34 | unverified |
| nes: pinky-nes15 | 168.88 | 172.86 | 0.98 | unverified |
| parsing: nom-json | 87.63 | 126.37 | 0.69 | unverified |
| raytracer: raytracer | 435.23 | 425.17 | 1.02 | unverified |
| svg: svg-parse-1 | 314.00 | 313.69 | 1.00 | unverified |
| svg: svg-render-1 | 101.87 | 104.56 | 0.97 | verified |
| text-search: regex-capture-1 | 1.29 | 1.18 | 1.09 | verified |
| text-search: regex-search-1 | 3.47 | 2.91 | 1.19 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52977589836) · [Results](results.json)
