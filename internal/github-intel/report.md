# Internal C++ source compilation

Fixed qualified cohort: **5,614 fixture groups / 5,724 translation units**, at `-O3`.

This measures object compilation of the common positive source subset, including driver startup. It does not replace the original assignment IR, ABI, diagnostic or runtime oracles. The fixed source selection is independent of timing; any failed compilation fails the run.

Measured compiler: `5c372eace30c7aad67cdea0da93715c9bc7e1526`. Input snapshot: `783dbfcf01360d923ff590d2048a0c1764761cc3`.

CPU: Intel(R) Xeon(R) 6975P-C. Workers per compiler: 4.

| Compiler | Accepted objects | Compile CPU seconds | Speed vs cppgm ↑ |
|---|---:|---:|---:|
| cppgm | 5724 / 5724 | 26.651 | 1.00× |
| gcc | 5724 / 5724 | 117.497 | 4.41× |
| clang | 5724 / 5724 | 148.640 | 5.58× |

One complete observation per compiler; sums include compiler subprocesses. Linking, execution and harness time are excluded. This is a compile-throughput observation, with no application-runtime score or claim about small changes.

[Host and compiler identities](metadata.json) · [Measured results](results.json)

[CI run](https://github.com/honkstar1/urustc/actions/runs/53202787784) · [Shared comparison records](records.json)

[Raw per-unit observations in CI artifacts](https://github.com/honkstar1/urustc/actions/runs/53202787784)
