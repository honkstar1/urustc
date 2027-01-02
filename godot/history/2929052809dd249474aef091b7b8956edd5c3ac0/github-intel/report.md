# Godot headless benchmarks

Compiler: `2929052809dd249474aef091b7b8956edd5c3ac0` · CPU: Intel(R) Xeon(R) 6975P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 906.80 | 232.92 |
| gcc | 3739.48 | 943.76 |
| clang | 3001.16 | 765.47 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.079× | 1.008× | 1.087× | 1.010× |
| arrays | 0.969× | 0.997× | 0.957× | 0.997× |
| strings | 0.983× | 1.002× | 0.971× | 1.002× |
| geometry | 1.046× | 0.961× | 1.047× | 0.953× |
| scene | 1.042× | 1.030× | 1.042× | 1.035× |

A/A variation above 2%: none. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.47 | 9.21 | 8.57 |
| arrays | 2.59 | 2.48 | 2.57 |
| strings | 41.00 | 39.76 | 41.08 |
| geometry | 6.09 | 6.38 | 5.79 |
| scene | 14.15 | 14.67 | 14.50 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 9.21 | 9.25 | -0.4% | `b694319b6` | steady |
| arrays | GCC | 2.48 | 2.48 | +0.0% | `b694319b6` | steady |
| strings | GCC | 39.76 | 39.76 | +0.0% | `b694319b6` | steady |
| geometry | GCC | 6.38 | 6.34 | +0.6% | `b694319b6` | steady |
| scene | GCC | 14.67 | 14.66 | +0.1% | `b694319b6` | steady |
| dispatch | Clang | 8.57 | 8.57 | -0.1% | `b694319b6` | steady |
| arrays | Clang | 2.57 | 2.59 | -0.7% | `b694319b6` | steady |
| strings | Clang | 41.08 | 40.98 | +0.2% | `b694319b6` | steady |
| geometry | Clang | 5.79 | 5.78 | +0.2% | `b694319b6` | steady |
| scene | Clang | 14.50 | 14.50 | +0.0% | `b694319b6` | steady |

## Toolchains

- cppgm: urc 0.19.1 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/honkstar1/urustc/actions/runs/53260633985)
