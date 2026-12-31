# Compiling and running programs of well-known crates for WASI

Measured compiler: urustc at `4a37bb15d`. Reference: rustc 1.101.0 (4fe83d837 2026-12-22). CPU: Intel(R) Xeon(R) 6973P-C. Jobs: 4.

urustc links modules itself. rustc uses `LLD 23.1.8 (/checkout/src/llvm-project/llvm 92e03afdfa564c44fe05fac9cc43180df9a9859d) (compatible with GNU linkers)` (rust-lld SHA-256 `7fa817a10335ee7ab49d5fef9805794fb4734eb89c72062dbab970c3bfc1b5d8`).

| Against rustc | Speed ↑ |
| --- | ---: |
| Compiling at `-O0` | 1.54× |
| Compiling at `-O3` | 1.70× |
| Generated code at `-O3` | 1.04× |

Speed is rustc’s time divided by urustc’s; higher is better. It is CPU time, except where the row says elapsed time.

## Change since the last published result

Against `9233eccba` on Intel(R) Xeon(R) 6975P-C. Advisory: hosted CPU times vary by several percent between runs.

Speed deltas omitted (different processor).

The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/f6508abb73c2cde84fc1aa5c27e8e6356a2cd823/collector) at `f6508abb7`, the benchmarks that the Rust project measures its compiler with. Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, over a small driver of this repository. Each process prepares its input and then measures the benchmark alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked unverified (9 verified, 26 unverified). A speed is the geometric mean over the programs, in which each program counts once.

The programs are WebAssembly modules, and wasmtime 50.0.1 (c307ec81d 2026-10-29) runs them. A module sees no CPU clock, so the costs of running are the time that passes. The time in which the host compiles the module is not in them.

## Compiling at `-O0`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.14 | 0.16 | 0.88 | 0.4 | 0.4 |
| bufreader | 4 | 0.30 | 0.33 | 0.91 | 0.5 | 0.5 |
| compression | 12 | 2.01 | 3.57 | 0.56 | 1.9 | 3.0 |
| css | 101 | 18.15 | 39.14 | 0.46 | 10.2 | 19.3 |
| fmt | 2 | 0.14 | 0.13 | 1.07 | 0.3 | 0.3 |
| hashmap | 11 | 0.61 | 0.95 | 0.64 | 0.7 | 0.9 |
| nbody | 2 | 0.14 | 0.14 | 0.98 | 0.3 | 0.3 |
| nes | 9 | 0.43 | 0.85 | 0.51 | 0.7 | 1.0 |
| parsing | 5 | 0.55 | 1.30 | 0.42 | 0.7 | 1.4 |
| raytracer | 9 | 0.59 | 0.63 | 0.93 | 2.0 | 2.0 |
| svg | 60 | 6.52 | 15.95 | 0.41 | 4.2 | 5.5 |
| text-search | 13 | 2.26 | 4.58 | 0.49 | 1.8 | 2.8 |

## Compiling at `-O3`

One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU time is that of the units that both compiled, the elapsed time that of the whole build.

| Program | Units | urustc (CPU s) | rustc (CPU s) | Ratio ↓ | urustc (elapsed s) | rustc (elapsed s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arc-rc | 2 | 0.30 | 0.49 | 0.63 | 0.6 | 0.8 |
| bufreader | 4 | 0.46 | 0.62 | 0.75 | 0.7 | 0.8 |
| compression | 12 | 5.67 | 11.53 | 0.49 | 4.7 | 8.9 |
| css | 101 | 42.61 | 71.19 | 0.60 | 32.5 | 46.0 |
| fmt | 2 | 0.22 | 0.28 | 0.79 | 0.4 | 0.5 |
| hashmap | 11 | 0.73 | 1.34 | 0.54 | 0.9 | 1.2 |
| nbody | 2 | 0.21 | 0.32 | 0.66 | 0.4 | 0.5 |
| nes | 9 | 0.77 | 1.41 | 0.54 | 0.9 | 1.4 |
| parsing | 5 | 0.90 | 2.14 | 0.42 | 1.0 | 2.1 |
| raytracer | 9 | 0.69 | 0.85 | 0.82 | 2.1 | 2.1 |
| svg | 60 | 16.99 | 38.62 | 0.44 | 7.3 | 12.2 |
| text-search | 13 | 6.39 | 12.01 | 0.53 | 3.9 | 6.4 |

## Programs at `-O3`

| Program | Speed ↑ | Verified | Unverified |
| --- | ---: | ---: | ---: |
| arc-rc | 1.35× | 0 | 16 |
| bufreader | 1.01× | 1 | 0 |
| compression | 0.99× | 2 | 0 |
| css | 1.17× | 0 | 1 |
| fmt | 0.93× | 2 | 0 |
| hashmap | 0.97× | 1 | 4 |
| nbody | 1.00× | 0 | 1 |
| nes | 1.14× | 0 | 1 |
| parsing | 1.07× | 0 | 1 |
| raytracer | 0.94× | 0 | 1 |
| svg | 0.93× | 1 | 1 |
| text-search | 1.03× | 2 | 0 |

## Benchmarks at `-O3`

| Benchmark | urustc (CPU ms) | rustc (CPU ms) | Ratio ↓ | Output check |
| --- | ---: | ---: | ---: | ---: |
| arc-rc: arc_alloc | 3.38 | 4.54 | 0.74 | unverified |
| arc-rc: arc_alloc_slice | 60.88 | 70.94 | 0.86 | unverified |
| arc-rc: arc_decrement | 0.90 | 0.98 | 0.91 | unverified |
| arc-rc: arc_deref | 0.02 | 0.03 | 0.48 | unverified |
| arc-rc: arc_deref_slice | 0.12 | 0.13 | 0.89 | unverified |
| arc-rc: arc_downgrade_upgrade | 1.84 | 2.08 | 0.89 | unverified |
| arc-rc: arc_drop | 4.09 | 4.38 | 0.93 | unverified |
| arc-rc: arc_increment | 0.97 | 1.01 | 0.96 | unverified |
| arc-rc: rc_alloc | 3.22 | 4.14 | 0.78 | unverified |
| arc-rc: rc_alloc_slice | 62.56 | 70.32 | 0.89 | unverified |
| arc-rc: rc_decrement | 0.89 | 0.89 | 1.00 | unverified |
| arc-rc: rc_deref | 0.02 | 0.03 | 0.50 | unverified |
| arc-rc: rc_deref_slice | 0.02 | 0.12 | 0.13 | unverified |
| arc-rc: rc_downgrade_upgrade | 1.87 | 1.98 | 0.95 | unverified |
| arc-rc: rc_drop | 4.07 | 4.12 | 0.99 | unverified |
| arc-rc: rc_increment | 0.97 | 0.93 | 1.04 | unverified |
| bufreader: bufreader_snappy | 67.48 | 68.33 | 0.99 | verified |
| compression: brotli-compress | 613.01 | 599.76 | 1.02 | verified |
| compression: brotli-decompress | 229.05 | 228.71 | 1.00 | verified |
| css: css-parse-fb | 141.58 | 165.34 | 0.86 | unverified |
| fmt: fmt-debug-derive | 197.11 | 190.27 | 1.04 | verified |
| fmt: fmt-write-str | 370.42 | 331.88 | 1.12 | verified |
| hashmap: hashmap_find_1m | 21.45 | 20.66 | 1.04 | unverified |
| hashmap: hashmap_find_misses_1m | 21.35 | 22.62 | 0.94 | unverified |
| hashmap: hashmap_insert_1m | 11.95 | 11.67 | 1.02 | unverified |
| hashmap: hashmap_iterate_1m | 2.03 | 2.32 | 0.88 | verified |
| hashmap: hashmap_remove_1m | 38.71 | 29.60 | 1.31 | unverified |
| nbody: nbody_5k | 961.15 | 960.91 | 1.00 | unverified |
| nes: pinky-nes15 | 279.88 | 319.72 | 0.88 | unverified |
| parsing: nom-json | 152.52 | 163.87 | 0.93 | unverified |
| raytracer: raytracer | 699.35 | 657.36 | 1.06 | unverified |
| svg: svg-parse-1 | 506.61 | 493.47 | 1.03 | unverified |
| svg: svg-render-1 | 208.11 | 183.65 | 1.13 | verified |
| text-search: regex-capture-1 | 22.82 | 22.24 | 1.03 | verified |
| text-search: regex-search-1 | 10.00 | 10.83 | 0.92 | verified |


[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52942221194) · [Results](results.json)
