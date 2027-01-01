# Godot headless benchmarks

Compiler: `5c372eace30c7aad67cdea0da93715c9bc7e1526` · CPU: Intel(R) Xeon(R) 6973P-C

Unmodified Godot 4.7.2 (`ed1daf0bf001b61586d9930840f2f1394092c079`), full headless release template, C++17 `-O3`, all default engine modules, 3D and computed GDScript dispatch retained. C files and final linking use GCC for all three builds.

Full-build times below are one clean build per compiler, including SCons and linking. They are not paired microbenchmark measurements.

| Compiler | Build CPU seconds | Build wall seconds |
|---|---:|---:|
| cppgm | 903.27 | 232.56 |
| gcc | 3710.06 | 936.87 |
| clang | 2962.15 | 757.67 |

Runtime ratios are **reference time / cppgm time: higher is better**. Work wall time excludes engine startup; process CPU time includes it. Fixed checked GDScript workloads exercise dispatch, arrays, strings, geometry and scene transforms; these are not rendering or game frame-rate measurements. Every checksum must match an independent calculation. Repeated work exceeds the configured pilot duration. Paired ABBA/BAAB blocks include A/A calibration before and after.

| Workload | vs GCC CPU | vs Clang CPU | vs GCC work wall | vs Clang work wall |
|---|---:|---:|---:|---:|
| dispatch | 1.083× | 1.007× | 1.090× | 1.008× |
| arrays | 0.971× | 1.000× | 0.958× | 0.999× |
| strings | 0.981× | 1.000× | 0.971× | 1.000× |
| geometry | 1.046× | 0.962× | 1.047× | 0.955× |
| scene | 1.046× | 1.030× | 1.049× | 1.036× |

A/A variation above 2%: strings gcc cpu after: 1.021×; strings gcc measured_wall after: 1.027×; scene gcc cpu before: 1.023×; scene gcc measured_wall before: 1.028×; scene clang cpu before: 1.032×; scene clang measured_wall before: 1.042×. Every observation is retained.

A GCC pilot sets the repeats for at least 0.4 s of work per observation. Process CPU time is user plus system time from wait4 resource usage, in microseconds. Address-space layout: randomized (`setarch -R` refused: setarch: failed to set personality to x86_64: Operation not permitted). The badge uses `measured_wall`.

Observations whose work wall time exceeds their process CPU time (off the CPU during the work): none.

Median `measured_wall` time per pass (one call over 100,000 iterations), in milliseconds:

| Workload | cppgm | gcc | clang |
|---|---:|---:|---:|
| dispatch | 8.12 | 8.87 | 8.17 |
| arrays | 2.47 | 2.37 | 2.46 |
| strings | 39.11 | 37.86 | 39.19 |
| geometry | 5.65 | 5.94 | 5.40 |
| scene | 13.23 | 13.88 | 13.65 |

## Reference binaries against earlier runs

Each reference binary's `measured_wall` time per pass is compared with the latest earlier run that has the same binary SHA-256 and the same CPU model. A change above 5% reads **reference moved**. The ratio of that workload then shows a change of the reference binary or of the runner, not of cppgm.

| Workload | Reference | This run (ms) | Earlier run (ms) | Change | Earlier revision | State |
|---|---|---:|---:|---:|---|---|
| dispatch | GCC | 8.87 | - | - | - | no earlier run |
| arrays | GCC | 2.37 | - | - | - | no earlier run |
| strings | GCC | 37.86 | - | - | - | no earlier run |
| geometry | GCC | 5.94 | - | - | - | no earlier run |
| scene | GCC | 13.88 | - | - | - | no earlier run |
| dispatch | Clang | 8.17 | - | - | - | no earlier run |
| arrays | Clang | 2.46 | - | - | - | no earlier run |
| strings | Clang | 39.19 | - | - | - | no earlier run |
| geometry | Clang | 5.40 | - | - | - | no earlier run |
| scene | Clang | 13.65 | - | - | - | no earlier run |

## Toolchains

- cppgm: urc 0.19.0 (host configuration: /usr/bin/g++)
- gcc: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- clang: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and build flags](metadata.json) · [Full-build observations](compile-observations.jsonl) · [Runtime observations](runtime-observations.jsonl)

[Shared comparison tables](standard/summary.md) · [Versioned records](standard/records.json) · [CI run and artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784)
