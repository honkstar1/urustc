# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `9233eccba`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6975P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.54× |
| Compiling at `-O3` | 1.73× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `766be12ee` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.548× | 1.537× | -0.7% |
| Compiling at `-O3` | 1.724× | 1.727× | +0.2% |
| Generated code at `-O3` | 1.026× | 1.030× | +0.4% |
| Standard library, CPU s | 0.0 | 0.0 | +3.5% |
| hashmap hashmap_find_misses_1m, CPU ms | 27.3 | 23.8 | -12.8% |
| hashmap hashmap_remove_1m, CPU ms | 46.7 | 41.7 | -10.8% |

57 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.15 | 0.17 | 0.90 | 0.4 | 0.5 |
| bufreader | 4 | 0.30 | 0.34 | 0.88 | 0.5 | 0.6 |
| compression | 12 | 2.08 | 3.65 | 0.57 | 2.0 | 3.2 |
| css | 101 | 18.90 | 39.30 | 0.48 | 10.7 | 19.5 |
| fmt | 2 | 0.14 | 0.14 | 1.01 | 0.4 | 0.4 |
| hashmap | 11 | 0.62 | 0.96 | 0.65 | 0.8 | 0.9 |
| nbody | 2 | 0.14 | 0.15 | 0.94 | 0.4 | 0.4 |
| nes | 9 | 0.43 | 0.82 | 0.53 | 0.7 | 1.0 |
| parsing | 5 | 0.51 | 1.22 | 0.42 | 0.7 | 1.3 |
| raytracer | 9 | 0.61 | 0.66 | 0.93 | 2.2 | 2.1 |
| svg | 60 | 6.72 | 16.10 | 0.42 | 4.2 | 5.6 |
| text-search | 13 | 2.36 | 4.68 | 0.50 | 1.9 | 2.9 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.27 | 0.46 | 0.59 | 0.6 | 0.8 |
| bufreader | 4 | 0.49 | 0.67 | 0.74 | 0.7 | 0.9 |
| compression | 12 | 5.78 | 12.21 | 0.47 | 4.8 | 9.5 |
| css | 101 | 43.59 | 74.56 | 0.58 | 33.2 | 48.5 |
| fmt | 2 | 0.23 | 0.30 | 0.74 | 0.4 | 0.5 |
| hashmap | 11 | 0.77 | 1.35 | 0.57 | 0.9 | 1.2 |
| nbody | 2 | 0.22 | 0.34 | 0.65 | 0.4 | 0.6 |
| nes | 9 | 0.81 | 1.54 | 0.52 | 1.0 | 1.5 |
| parsing | 5 | 0.98 | 2.29 | 0.43 | 1.1 | 2.2 |
| raytracer | 9 | 0.73 | 0.88 | 0.83 | 2.2 | 2.3 |
| svg | 60 | 18.15 | 41.26 | 0.44 | 7.8 | 13.2 |
| text-search | 13 | 6.87 | 12.95 | 0.53 | 4.2 | 6.7 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.28× | 0 | 16 |
| bufreader | 1.00× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.18× | 0 | 1 |
| fmt | 0.94× | 2 | 0 |
| hashmap | 0.97× | 1 | 4 |
| nbody | 1.02× | 0 | 1 |
| nes | 1.07× | 0 | 1 |
| parsing | 1.07× | 0 | 1 |
| raytracer | 0.94× | 0 | 1 |
| svg | 0.93× | 1 | 1 |
| text-search | 1.03× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.47 | 4.18 | 0.83 | unverified |
| arc-rc: arc_alloc_slice | 46.49 | 50.64 | 0.92 | unverified |
| arc-rc: arc_decrement | 0.97 | 0.96 | 1.01 | unverified |
| arc-rc: arc_deref | 0.02 | 0.03 | 0.51 | unverified |
| arc-rc: arc_deref_slice | 0.13 | 0.13 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.99 | 2.08 | 0.96 | unverified |
| arc-rc: arc_drop | 4.43 | 4.41 | 1.01 | unverified |
| arc-rc: arc_increment | 1.05 | 1.02 | 1.03 | unverified |
| arc-rc: rc_alloc | 3.46 | 4.06 | 0.85 | unverified |
| arc-rc: rc_alloc_slice | 47.68 | 52.72 | 0.90 | unverified |
| arc-rc: rc_decrement | 0.96 | 0.97 | 1.00 | unverified |
| arc-rc: rc_deref | 0.02 | 0.03 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.13 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 2.02 | 1.99 | 1.01 | unverified |
| arc-rc: rc_drop | 4.42 | 4.42 | 1.00 | unverified |
| arc-rc: rc_increment | 1.04 | 1.02 | 1.02 | unverified |
| bufreader: bufreader_snappy | 76.47 | 76.17 | 1.00 | verified |
| compression: brotli-compress | 674.07 | 659.06 | 1.02 | verified |
| compression: brotli-decompress | 248.96 | 249.11 | 1.00 | verified |
| css: css-parse-fb | 147.81 | 174.13 | 0.85 | unverified |
| fmt: fmt-debug-derive | 210.80 | 203.73 | 1.03 | verified |
| fmt: fmt-write-str | 392.31 | 359.20 | 1.09 | verified |
| hashmap: hashmap_find_1m | 22.82 | 22.21 | 1.03 | unverified |
| hashmap: hashmap_find_misses_1m | 23.79 | 25.20 | 0.94 | unverified |
| hashmap: hashmap_insert_1m | 12.58 | 11.90 | 1.06 | unverified |
| hashmap: hashmap_iterate_1m | 2.23 | 2.59 | 0.86 | verified |
| hashmap: hashmap_remove_1m | 41.66 | 31.81 | 1.31 | unverified |
| nbody: nbody_5k | 1,038.39 | 1,056.49 | 0.98 | unverified |
| nes: pinky-nes15 | 302.41 | 323.41 | 0.94 | unverified |
| parsing: nom-json | 164.80 | 176.36 | 0.93 | unverified |
| raytracer: raytracer | 756.36 | 713.03 | 1.06 | unverified |
| svg: svg-parse-1 | 567.65 | 558.67 | 1.02 | unverified |
| svg: svg-render-1 | 226.08 | 197.34 | 1.15 | verified |
| text-search: regex-capture-1 | 24.54 | 24.25 | 1.01 | verified |
| text-search: regex-search-1 | 11.06 | 11.86 | 0.93 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52910826791) · [Results](results.json)
