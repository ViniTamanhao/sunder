# Security model

The protected asset is a per-run in-memory map in the native process. The experiment models an extension attempting a write with no grant and a dependency authorized to write. The operator controls the composition and local artifact paths. The host itself has ordinary Linux process authority.

**Trusted computing base.** Correct isolation depends on Wasmtime, its compiler, canonical ABI machinery, generated bindings, the SUNDER bridge and broker, the build chain and the host operating system. The operator must select the intended bytes for each role. A substituted storage artifact gets the storage role. There is no content verification.

**Enforcement.** Separate stores carry host-assigned identities. The protected operation takes only numeric key and value arguments. There is no guest-supplied identity to spoof. A matching storage grant is required before insertion, including replacement of an existing key. Unrecognized and plugin identities are denied. The two guests share host state only through mediated functions. Missing service imports fail pre-instantiation. Linked broker imports can return a typed permission error at execution.

**Evidence.** The unit test checks overwrite denial, unknown identity and revocation. The integration tests load both guest binaries, observe the plugin's direct denial, verify the full map, vary the typed sample and remove the binding and grant separately. A trapping replacement service demonstrates that calls actually enter the bound guest and that traps propagate. An unknown host import fails to resolve. [Execution tests](../tests/execution.rs)

**Confused deputy.** A plugin chooses a sample that causes a privileged write. This storage guest fixes the destination key. Its host grant permits arbitrary numeric keys, so an authorized replacement or faulty implementation could misuse the grant. The inspector's route describes potential reachability. It cannot prove a destination, invocation, frequency or purpose from the signature alone.

**Limits.** Capability isolation does not establish complete information-flow security. Return values, timing and repeated calls can carry information. CPU time, guest memory, compilation and host allocation have no comprehensive budgets. Stores share a process. Runtime or host vulnerabilities may invalidate isolation assumptions. The audit of two probes is a demonstration check, independent of the broker's access decision. This prototype is unsuitable for arbitrary production untrusted workloads.
