# Security model

The protected asset is a per-run host-owned numeric map. The operator trusts the manifest, artifact selection, Linux host, native embedding, toolchain, Wasmtime compiler/runtime and generated ABI machinery. Guest code can be untrusted within the demonstrated interface boundary. The native process itself has ordinary OS privileges.

The host assigns an identity to each store at construction. Bindings select the provider store and its actual guest export. They pass a sample and a result across stores. A protected write takes only a key and value. The broker consults the calling store's identity and explicit grants before insertion or overwrite. Every other caller receives permission-denied. The adapter's presence alone allows a request. Each linker starts empty and adds only recognized imports. No WASI context, environment, filesystem, socket or resource table is supplied.

A privileged dependency can act as a confused deputy. An extension can ask storage to change key 7 despite having no write grant. The interface does not accept a destination key. A substituted storage guest with the same grant could choose a different destination. Inspection exposes the potential route and its terminal grant without proving guest behavior or tracking information flow.

A single validation retains prepared artifacts through execution. Paths and symlinks remain mutable between invocations and different files can be read at different times. The graph supplies no artifact integrity or provenance guarantee. Each run begins with an empty map. Initialization may execute guest code, and a later trap provides no transactional rollback. Validation and inspection stop before initialization.

Execution supports synchronous acyclic calls over a bounded scalar interface registry. It rejects binding cycles before any store is instantiated. Resource handles, arbitrary interfaces, concurrency and reentrant calls are outside the supported boundary. Compilation, host stack, guest memory, CPU and audit allocations lack comprehensive budgets. Extremely deep runnable chains or hostile resource consumption can exhaust the host. The experiment supplies no production availability guarantee.

Tests check actual guest calls and broker outcomes, independent identities, overwritten on-disk bytes, an initialization trap, unknown imports, nested traps and denied overwrites. Runtime isolation still depends on the trusted implementation. [Execution tests](../tests/execution.rs) · [Broker](../src/broker.rs)

## Locked execution

The trusted computing base includes the host executable and its profile implementation, Wasmtime and adapters, the operating system and the trusted expected contract or its independently obtained digest. An operator may treat current manifest paths and bytes as candidates for comparison. Validation requires exact matches for the component set, bytes, bindings, grants, composition name, entrypoint and execution profile before instantiating any guest.

Changing both the composition and the expected contract can yield a self-consistent replacement. Trust the reviewed file's delivery channel or pin its digest separately. A hash cannot establish authorship, provenance or code safety. A malicious host can bypass verification and its own broker. The runtime executable has no cryptographic attestation. Locked execution verifies the input and policy. It gives no general guarantee of deterministic guest outputs.

Replacement after verification cannot redirect the retained prepared component. Unlocked execution still accepts any currently valid compatible implementation. Authorized guests may misuse existing grants and graph analysis cannot prove actual guest behavior. Bounds on resource consumption and production-grade adversarial hardening remain future work. [Evidence](experiments.md)
