# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `5c372eace`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: AMD EPYC 9V74 80-Core Processor. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.54× |
| Compiling at `-O3` | 1.68× |
| Generated code at `-O3` | 1.02× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `f24d6f61b` on AMD EPYC 7763 64-Core Processor. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.17 | 0.19 | 0.87 | 0.5 | 0.5 |
| bufreader | 4 | 0.38 | 0.39 | 0.98 | 0.6 | 0.6 |
| compression | 12 | 2.38 | 4.26 | 0.56 | 2.3 | 3.7 |
| css | 101 | 24.71 | 47.76 | 0.52 | 12.9 | 23.5 |
| fmt | 2 | 0.15 | 0.19 | 0.82 | 0.4 | 0.4 |
| hashmap | 11 | 0.74 | 1.13 | 0.66 | 0.9 | 1.1 |
| nbody | 2 | 0.16 | 0.18 | 0.89 | 0.4 | 0.4 |
| nes | 9 | 0.53 | 0.97 | 0.55 | 0.9 | 1.1 |
| parsing | 5 | 0.63 | 1.46 | 0.43 | 0.8 | 1.6 |
| raytracer | 9 | 0.77 | 0.81 | 0.95 | 2.5 | 2.5 |
| svg | 60 | 8.17 | 19.29 | 0.42 | 4.9 | 6.7 |
| text-search | 13 | 2.68 | 5.44 | 0.49 | 2.1 | 3.3 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.30 | 0.47 | 0.64 | 0.6 | 0.8 |
| bufreader | 4 | 0.56 | 0.71 | 0.78 | 0.8 | 0.9 |
| compression | 12 | 6.03 | 12.67 | 0.48 | 5.0 | 9.9 |
| css | 101 | 41.21 | 81.64 | 0.50 | 27.0 | 52.2 |
| fmt | 2 | 0.25 | 0.32 | 0.78 | 0.5 | 0.6 |
| hashmap | 11 | 0.92 | 1.47 | 0.62 | 1.1 | 1.3 |
| nbody | 2 | 0.25 | 0.35 | 0.73 | 0.5 | 0.6 |
| nes | 9 | 0.89 | 1.58 | 0.56 | 1.1 | 1.6 |
| parsing | 5 | 1.05 | 2.39 | 0.44 | 1.2 | 2.4 |
| raytracer | 9 | 0.85 | 0.99 | 0.86 | 2.5 | 2.6 |
| svg | 60 | 19.48 | 43.49 | 0.45 | 8.2 | 14.1 |
| text-search | 13 | 7.09 | 14.36 | 0.49 | 4.4 | 7.8 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.23× | 0 | 16 |
| bufreader | 0.91× | 1 | 0 |
| compression | 1.01× | 2 | 0 |
| css | 1.13× | 0 | 1 |
| fmt | 0.96× | 2 | 0 |
| hashmap | 0.97× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.05× | 0 | 1 |
| parsing | 1.07× | 0 | 1 |
| raytracer | 1.09× | 0 | 1 |
| svg | 0.91× | 1 | 1 |
| text-search | 0.91× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 4.93 | 5.26 | 0.94 | unverified |
| arc-rc: arc_alloc_slice | 32.61 | 34.87 | 0.94 | unverified |
| arc-rc: arc_decrement | 0.42 | 0.41 | 1.02 | unverified |
| arc-rc: arc_deref | 0.02 | 0.03 | 0.50 | unverified |
| arc-rc: arc_deref_slice | 0.14 | 0.14 | 1.00 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.66 | 1.72 | 0.97 | unverified |
| arc-rc: arc_drop | 6.14 | 6.41 | 0.96 | unverified |
| arc-rc: arc_increment | 0.92 | 0.98 | 0.93 | unverified |
| arc-rc: rc_alloc | 4.86 | 5.23 | 0.93 | unverified |
| arc-rc: rc_alloc_slice | 30.47 | 36.39 | 0.84 | unverified |
| arc-rc: rc_decrement | 0.42 | 0.41 | 1.02 | unverified |
| arc-rc: rc_deref | 0.03 | 0.07 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.03 | 0.14 | 0.25 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.71 | 1.53 | 1.12 | unverified |
| arc-rc: rc_drop | 6.13 | 6.48 | 0.95 | unverified |
| arc-rc: rc_increment | 0.92 | 0.98 | 0.93 | unverified |
| bufreader: bufreader_snappy | 88.01 | 79.71 | 1.10 | verified |
| compression: brotli-compress | 740.54 | 744.59 | 0.99 | verified |
| compression: brotli-decompress | 243.29 | 244.77 | 0.99 | verified |
| css: css-parse-fb | 200.54 | 227.27 | 0.88 | unverified |
| fmt: fmt-debug-derive | 257.78 | 248.82 | 1.04 | verified |
| fmt: fmt-write-str | 507.39 | 482.90 | 1.05 | verified |
| hashmap: hashmap_find_1m | 42.54 | 37.12 | 1.15 | unverified |
| hashmap: hashmap_find_misses_1m | 35.26 | 35.00 | 1.01 | unverified |
| hashmap: hashmap_insert_1m | 17.91 | 19.20 | 0.93 | unverified |
| hashmap: hashmap_iterate_1m | 2.04 | 2.33 | 0.87 | verified |
| hashmap: hashmap_remove_1m | 70.62 | 57.21 | 1.23 | unverified |
| nbody: nbody_5k | 1,345.19 | 1,350.03 | 1.00 | unverified |
| nes: pinky-nes15 | 365.11 | 384.84 | 0.95 | unverified |
| parsing: nom-json | 211.39 | 226.35 | 0.93 | unverified |
| raytracer: raytracer | 939.06 | 1,023.69 | 0.92 | unverified |
| svg: svg-parse-1 | 657.11 | 685.41 | 0.96 | unverified |
| svg: svg-render-1 | 303.50 | 238.96 | 1.27 | verified |
| text-search: regex-capture-1 | 24.52 | 19.96 | 1.23 | verified |
| text-search: regex-search-1 | 11.75 | 12.02 | 0.98 | verified |


[CI run and complete artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784) · [Results](results.json)
