# Runtime measurements · 2026-12-12

Host revision 26f431f against 2c66f73 on the same Ryzen 7 5700U, Linux 7.3.8-300.fc45.x86_64, Rust 1.100.1, Wasmtime 51.0.1. Cargo optimized release and bench profiles. Run `scripts/benchmark.sh` or pass the path to an independently built trusted baseline binary. The comparison used the release binary preserved from the initial clean checkout before edits. Both CLI runs consumed the same four-build guest set, using the three guests in examples/multi-hop and a fresh lock in each host's format. The historical binary only runs the known demo. The benchmark uses Python 3 and GNU timeout.

Each row discards four warmups then sorts 31 wall-clock samples. Median and nearest-rank p95 are samples 16 and 30. All values below are microseconds. No cache eviction, frequency pinning, workload isolation or confidence intervals. Measurements include allocator and scheduler noise. The two versions ran sequentially. No inference about a stable regression percentage follows from these samples.

| Fresh process | 0.3.1 median | p95 | 0.4.0 median | p95 |
|---|---:|---:|---:|---:|
| validate | 13613 | 14851 | 17749 | 18766 |
| verify | 13536 | 14214 | 16859 | 17968 |
| run locked | 13982 | 14951 | 16506 | 17335 |

CLI elapsed includes process launch, I/O, fresh compilation, diagnostics and teardown. Locked run rose about 2.52 ms in this sample. Variation even reverses the expected ordering of run and verify. Avoid subtracting these rows to estimate execution. One separate GNU time observation of the locked JSON run gave 13176 KiB maximum RSS. The three stores reported 1114112 reserved linear bytes each. Neither observation limits resident memory.

| In-process workload | Median | p95 |
|---|---:|---:|
| Parse multi-hop TOML as a table | 17.670 | 20.324 |
| Read and SHA-256 plugin | 13.409 | 13.829 |
| Compile plugin on existing metered engine | 7965 | 8336 |
| Fresh three-store preparation including validation | 20889 | 21536 |
| Project canonical contract and digest | 7.682 | 8.102 |
| Verify pre-parsed lock including preparation | 21112 | 21573 |
| Offline equal-record comparison | 7.193 | 7.612 |
| Graph construction and plugin traversal | 2.375 | 2.445 |
| Prepared multi-hop run | 1128 | 1286 |
| Prepared scalar return | 465 | 558 |
| Prepared infinite loop until fuel failure | 575 | 752 |
| Prepared service calls x1 / x400 | 729 / 1086 | 845 / 1216 |
| Prepared denied puts x1 / x400 | 455 / 480 | 568 / 672 |

Prepared rows exclude preparation by constructing a fresh composition outside each timing. They include worker and timer lifecycle, component initialization, calls, accounting and destruction. Multi-hop uses defaults. Synthetic prepared rows use 100000 total fuel. The service performs a denied write per call. The difference between 400 and one call suggests roughly 0.90 µs per additional mediated round trip including that write. The denied put difference falls within substantial scheduling noise. Neither isolates pure counter costs. No separate native limiter cost was established. Parsing alone omits declaration validation. Preparation includes it.

| Trusted core module | Init median / p95 | Sum median / p95 |
|---|---:|---:|
| Plain | 1.886 / 2.374 | 19.136 / 19.486 |
| Fuel | 1.886 / 1.956 | 45.746 / 47.771 |
| Fuel and epoch checks | 1.886 / 1.956 | 60.552 / 73.263 |

The core-only probe instantiates a compiled fixed module on a reused store and separately times a typed 50000-iteration sum. Fuel starts at 100 million where enabled. Epoch checks target tick one with no timer. This isolates instrumentation on a tight loop. It excludes the component ABI, timer, native adapters and application behavior. The unmetered probe exists only in the benchmark executable. Production paths always meter guests.

## v0.4.1 corrective measurements

Revision 9d455e2 against the preserved f7b028f release executable on the same Ryzen 7 5700U, Linux 7.3.8-300.fc45.x86_64, Wasmtime 51.0.1 and Rust 1.100.1. The historical rows above remain tied to 26f431f. The corrected harness explicitly selects the pinned Cargo driver and rustc and clears compiler wrappers. The run succeeded even with RUSTUP_TOOLCHAIN=missing, RUSTC=/missing and RUSTC_WRAPPER=/missing. Reproduce with `scripts/benchmark.sh /path/to/sunder-0.4.0` using a trusted baseline executable. Omit the argument for current-only measurements. The same four warmups, 31 observations and median/p95 ranks apply. Timings are microseconds.

| Trusted core module | Default median / p95 | 2 MiB median / p95 |
|---|---:|---:|
| Instantiate and drop | 16.412 / 17.879 | 14.876 / 19.346 |
| 50000 byte loads in a loop | 95.960 / 110.278 | 147.572 / 163.356 |
| Grow by 32 pages and drop | 11.314 / 12.012 | 1420.201 / 1541.304 |

The fixed module starts with 17 pages. Both variants enable fuel and epoch checks. The probe changes only memory settings and uses fresh stores for initialization and growth. Timed growth includes export lookup, relocation when needed, and teardown. The old reservation accommodates 49 pages in place. The new one must move. The load loop runs on an already grown memory. This benchmark exposes potentially significant relocation and bounds-check costs that the small demo does not exercise.

Linux /proc/self/status VmSize snapshots in KiB, once per configuration after warmup, were 18864 before, 4278704 instantiated and 4278704 grown for defaults. Revised values were 19124, 86708 and 89844. The initial virtual-size delta fell from 4160 MiB to 66 MiB. These snapshots exclude transient peaks and do not measure resident pages. In a separate supervised run under a 1 GiB address-space ceiling, the old locked demo failed with an mmap request of 0x104000000 bytes. The new locked demo returned 100042. See [multi-memory checks](adversarial-tests.md).

| In-process corrected harness | Median | p95 |
|---|---:|---:|
| Bounded manifest read | 15.364 | 21.581 |
| Bounded historical format 2 demo lock read | 17.250 | 18.089 |
| Bounded plugin read and hash | 20.882 | 21.231 |
| Raw plugin read and hash | 13.409 | 13.828 |
| Prepare three | 21017.722 | 21684.556 |
| Prepared three | 1087.483 | 1239.804 |

The bounded cases compile the production input module directly, sharing its flags, descriptor checks, byte ceilings and bounded reader. Read-only rows omit parsing. The raw comparator uses fs::read only on the fixed trusted fixture. The original plugin row above also used raw reads.

| Fresh CLI with same three guests | 0.4.0 median / p95 | 0.4.1 median / p95 |
|---|---:|---:|
| Validate | 16054 / 17597 | 15973 / 16497 |
| Verify | 16095 / 17183 | 16066 / 17531 |
| Locked run | 16811 / 17863 | 16850 / 20393 |

Each binary generated its own profile-specific lock before timing. The CLI results include every corrective change and process launch. Similar medians on this workload do not demonstrate equivalent costs on growth-heavy workloads. No measured value establishes a latency ceiling.
