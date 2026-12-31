# Godot headless benchmarks

Compiler: `4a37bb15dc7ce8da8ae8d85e2afbed26c6f2bfdf` · CPU: AMD EPYC 7763 64-Core Processor

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 1414.42 | 363.61 |
| gcc | 5500.18 | 1391.87 |
| clang | 5481.70 | 1393.29 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.117× | 1.352× | 1.150× | 1.465× |
| arrays | 0.817× | 0.918× | 0.780× | 0.910× |
| strings | 0.992× | 0.979× | 0.988× | 0.981× |
| geometry | 0.977× | 0.965× | 0.971× | 0.965× |
| scene | 1.099× | 1.068× | 1.127× | 1.097× |

A/A variation above 2%: dispatch gcc cpu before: 1.026×; dispatch gcc cpu after: 1.031×; dispatch gcc measured_wall before: 1.032×; dispatch gcc measured_wall after: 1.035×. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 14.24 | 16.34 | 20.88 |
| arrays | 5.32 | 4.15 | 4.83 |
| strings | 54.51 | 53.95 | 53.61 |
| geometry | 14.31 | 13.83 | 13.79 |
| scene | 23.10 | 26.15 | 25.37 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 16.34 | 17.34 | -5.8% | `9233eccba` | **reference moved** |
| arrays | GCC | 4.15 | 4.15 | +0.0% | `9233eccba` | steady |
| strings | GCC | 53.95 | 54.67 | -1.3% | `9233eccba` | steady |
| geometry | GCC | 13.83 | 13.85 | -0.1% | `9233eccba` | steady |
| scene | GCC | 26.15 | 25.80 | +1.3% | `9233eccba` | steady |
| dispatch | Clang | 20.88 | 14.51 | +43.9% | `9233eccba` | **reference moved** |
| arrays | Clang | 4.83 | 4.83 | -0.0% | `9233eccba` | steady |
| strings | Clang | 53.61 | 53.55 | +0.1% | `9233eccba` | steady |
| geometry | Clang | 13.79 | 10.95 | +25.9% | `9233eccba` | **reference moved** |
| scene | Clang | 25.37 | 25.59 | -0.9% | `9233eccba` | steady |

## Toolchains

- cppgm: urc 0.18.7 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/urustc/urustc/actions/runs/52942221194)
