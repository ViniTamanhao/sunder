# Adversarial verification

Run `scripts/build-guests.sh` then `cargo test --locked --test adversarial`. The normal check script includes this suite. Tests assemble real Component Model binaries with the locked wat dev dependency and combine them with release Rust guests. Each adversarial CLI command runs under GNU timeout (10 seconds, kill after one more). A timeout, signal or wrong status fails the assertion. No privileged isolation or host exhaustion is required. Separate finite execution tests exercise the consuming library API.

| Case | Observed result |
|---|---|
| A, B · Infinite entry and core start | 500 fuel terminated each in its own phase. A separate billion-unit entry loop hit the 50 ms deadline. |
| C, D · Linear memory | 65535 bytes rejected one initial page. A second page via grow failed at 65536. Two memories failed at 100000 and succeeded at 131072, reporting 131072 reserved. Two stores could not share 120000 for two pages. |
| E · Tables and counts | Two initial slots or growth from one to two failed at one. Engine-declared maxima separately triggered memory_allocation and table_allocation. Two tables, memories or core instances failed with the respective object cap set to one. |
| F · Zero grants | Attempt 33 hit a 32-operation cap. 32 denials, three details, 29 dropped and no keys. |
| G · Granted writes | Two successful distinct writes survived rejection of a third. Replacing a single key at capacity succeeded 32 times before termination. |
| H · Repeated dependency | Five completed calls plus five provider writes. Attempt six hit the service cap or host attempt eleven. A 400-unit provider share ran out after repeated calls. |
| I, K · Nested failure | Real plugin and relay reached a looping storage export. The 60-unit storage share failed at depth two. The report retained the downstream ID. Ordinary unreachable traps remained distinct. |
| J · Depth | Seven-edge declaration rejected before artifacts. Depth one prevented the second edge of a real chain. |
| L · Candidate review | Explicit default produced byte-identical JSON. Changed resource policy failed before a missing artifact could be opened. Offline diff showed both directions. Legacy verification refused. |
| M · Input | Directory, writerless FIFO, oversized manifest, lock, artifact and repeated large references, invalid integers, unknown field and excessive graph counts rejected. Reader unit test stopped after one overflow byte. |
| N · Isolation | In one process, host caps 2, 4, 2, 4 produced failure, success, failure, success with independent attempts and maps. Four concurrent runs with mixed limits returned their own results. A separate integration binary found no remaining named deadline worker under /proc/self/task after joining them. |

See [subprocess assertions](../tests/adversarial.rs), [initialization and successive invocation tests](../tests/execution.rs) and [input boundaries](../src/input.rs). The epoch experiment checks the reported deadline outcome, without asserting exact timing. No hostile kernel, actual OOM, forced worker creation failure, clock starvation, pathological compiler load or native stack crash was induced. These are targeted regressions, not an exhaustive security assessment.

## Corrective probes for v0.4.1

All commands launched by [the adversarial integration suite](../tests/adversarial.rs) now run inside the timeout under util-linux prlimit with RLIMIT_AS set to 1073741824 bytes. This is an external test constraint. It covers the process including compilation. No address-space ceiling is installed by the public host.

| Probe | Observed result |
|---|---|
| Internal handle | The first canonical resource.new failed with component_handles in a core start and separately in the entrypoint. |
| Memory32 and memory64 | Two stores instantiated six memories. The entry store grew both index widths past 2 MiB, wrote beyond the initial mapping and charged 83 pages. The other store charged three. Reducing the total by one byte rejected growth. An out-of-bounds memory64 read trapped. |
| Bulk interruption | A 48 MiB fill followed by a protected put succeeded with sufficient fuel and time. With 1000 fuel or a 2 ms deadline, execution failed with zero entries. This tests the eventual outcome. It cannot determine the exact interrupt instant or guarantee latency. |
| Exclusive fuel | The one-put guest failed at one, two, five and six fuel units and succeeded at seven. Two and five reached the host without a write. Six retained an earlier write. A depleted start and a depleted service caller also recorded attempts without a write or provider entry. |
| Canonical ABI | A looping post-return exhausted fuel. An invalid result discriminant and a result pointer outside memory failed with runtime_error and no receipt. Classification remains coarse. |
| Stack and diagnostics | The seven-store chain ran at six edges. Replacing its leaf with recursive guest code produced wasm_stack in node6. A separate 120-level named guest backtrace was clipped at the diagnostic ceiling. |
| CLI and records | Explicit and default text agreed including on failure. Truncation matched JSON. Missing entrypoints failed preparation in both modes. Both prior profiles remained readable offline. Bounded v1 failed locked execution before opening a missing manifest. |

Run `cargo test --locked --test adversarial` after the guest build. The [review log](reviews/v0.4.0-independent-review.md) separates historical failures from these checks.
