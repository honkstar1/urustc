# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `292905280`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.47× |
| Compiling at `-O3` | 1.68× |
| Generated code at `-O3` | 1.03× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `5c372eace` on AMD EPYC 9V74 80-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

| Figure | Then | Now | Change |
| --- | ---: | ---: | ---: |
| Compiling at `-O0` | 1.542× | 1.468× | -4.8% |
| Compiling at `-O3` | 1.681× | 1.685× | +0.2% |
| Generated code at `-O3` | 1.016× | 1.033× | +1.7% |
| Standard library, CPU s | 0.0 | 0.0 | -4.1% |
| arc-rc arc_decrement, CPU ms | 0.4 | 0.3 | -34.6% |
| arc-rc arc_deref, CPU ms | 0.0 | 0.0 | +98.9% |
| arc-rc rc_deref, CPU ms | 0.0 | 0.0 | -49.7% |
| arc-rc rc_deref_slice, CPU ms | 0.0 | 0.0 | -49.7% |
| hashmap hashmap_remove_1m, CPU ms | 70.6 | 82.2 | +16.5% |

54 other figures changed little: counts and sizes by less than 2%, CPU times by less than 10%.

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.17 | 0.20 | 0.87 | 0.5 | 0.5 |
| bufreader | 4 | 0.36 | 0.40 | 0.91 | 0.6 | 0.6 |
| compression | 12 | 2.45 | 4.15 | 0.59 | 2.3 | 3.6 |
| css | 101 | 24.64 | 46.70 | 0.53 | 13.0 | 23.1 |
| fmt | 2 | 0.15 | 0.16 | 0.97 | 0.4 | 0.4 |
| hashmap | 11 | 0.76 | 1.15 | 0.66 | 1.0 | 1.1 |
| nbody | 2 | 0.17 | 0.17 | 0.98 | 0.4 | 0.4 |
| nes | 9 | 0.55 | 0.97 | 0.57 | 0.9 | 1.1 |
| parsing | 5 | 0.64 | 1.38 | 0.47 | 0.8 | 1.5 |
| raytracer | 9 | 0.82 | 0.77 | 1.06 | 2.5 | 2.4 |
| svg | 60 | 8.29 | 18.80 | 0.44 | 5.0 | 6.6 |
| text-search | 13 | 2.83 | 5.39 | 0.52 | 2.2 | 3.3 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.31 | 0.50 | 0.61 | 0.6 | 0.8 |
| bufreader | 4 | 0.55 | 0.70 | 0.78 | 0.8 | 0.9 |
| compression | 12 | 6.08 | 13.00 | 0.47 | 5.0 | 10.0 |
| css | 101 | 41.53 | 80.85 | 0.51 | 27.3 | 51.4 |
| fmt | 2 | 0.24 | 0.32 | 0.75 | 0.5 | 0.6 |
| hashmap | 11 | 0.90 | 1.47 | 0.61 | 1.0 | 1.3 |
| nbody | 2 | 0.25 | 0.36 | 0.70 | 0.5 | 0.6 |
| nes | 9 | 0.89 | 1.63 | 0.55 | 1.1 | 1.6 |
| parsing | 5 | 1.07 | 2.39 | 0.45 | 1.2 | 2.3 |
| raytracer | 9 | 0.90 | 1.01 | 0.90 | 2.6 | 2.6 |
| svg | 60 | 19.72 | 43.48 | 0.45 | 8.4 | 14.1 |
| text-search | 13 | 7.25 | 13.74 | 0.53 | 4.4 | 7.3 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.32× | 0 | 16 |
| bufreader | 0.91× | 1 | 0 |
| compression | 1.01× | 2 | 0 |
| css | 1.14× | 0 | 1 |
| fmt | 0.96× | 2 | 0 |
| hashmap | 0.96× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.03× | 0 | 1 |
| parsing | 1.13× | 0 | 1 |
| raytracer | 1.20× | 0 | 1 |
| svg | 0.91× | 1 | 1 |
| text-search | 0.91× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.90 | 5.24 | 0.94 | unverified |
| arc-rc: arc_alloc_slice | 32.59 | 35.26 | 0.92 | unverified |
| arc-rc: arc_decrement | 0.27 | 0.41 | 0.66 | unverified |
| arc-rc: arc_deref | 0.03 | 0.03 | 1.00 | unverified |
| arc-rc: arc_deref_slice | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.66 | 1.71 | 0.97 | unverified |
| arc-rc: arc_drop | 6.13 | 6.42 | 0.96 | unverified |
| arc-rc: arc_increment | 0.92 | 0.98 | 0.93 | unverified |
| arc-rc: rc_alloc | 4.89 | 5.22 | 0.94 | unverified |
| arc-rc: rc_alloc_slice | 30.74 | 37.04 | 0.83 | unverified |
| arc-rc: rc_decrement | 0.41 | 0.41 | 1.00 | unverified |
| arc-rc: rc_deref | 0.02 | 0.07 | 0.25 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.14 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.72 | 1.53 | 1.12 | unverified |
| arc-rc: rc_drop | 6.12 | 6.49 | 0.94 | unverified |
| arc-rc: rc_increment | 0.93 | 0.98 | 0.95 | unverified |
| bufreader: bufreader_snappy | 88.03 | 79.74 | 1.10 | verified |
| compression: brotli-compress | 731.70 | 744.73 | 0.98 | verified |
| compression: brotli-decompress | 242.55 | 243.35 | 1.00 | verified |
| css: css-parse-fb | 199.95 | 228.11 | 0.88 | unverified |
| fmt: fmt-debug-derive | 260.92 | 250.40 | 1.04 | verified |
| fmt: fmt-write-str | 503.24 | 481.24 | 1.05 | verified |
| hashmap: hashmap_find_1m | 44.97 | 41.35 | 1.09 | unverified |
| hashmap: hashmap_find_misses_1m | 35.84 | 36.47 | 0.98 | unverified |
| hashmap: hashmap_insert_1m | 18.23 | 19.35 | 0.94 | unverified |
| hashmap: hashmap_iterate_1m | 2.00 | 2.34 | 0.86 | verified |
| hashmap: hashmap_remove_1m | 82.23 | 58.88 | 1.40 | unverified |
| nbody: nbody_5k | 1,345.34 | 1,350.07 | 1.00 | unverified |
| nes: pinky-nes15 | 372.56 | 384.99 | 0.97 | unverified |
| parsing: nom-json | 198.44 | 225.21 | 0.88 | unverified |
| raytracer: raytracer | 963.25 | 1,155.60 | 0.83 | unverified |
| svg: svg-parse-1 | 657.16 | 688.17 | 0.95 | unverified |
| svg: svg-render-1 | 304.69 | 238.78 | 1.28 | verified |
| text-search: regex-capture-1 | 24.64 | 19.94 | 1.24 | verified |
| text-search: regex-search-1 | 11.69 | 11.98 | 0.98 | verified |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985) · [Results](results.json)
