# Security model

The protected asset is a per-run host-owned numeric map. The operator trusts the manifest, artifact selection, Linux host, native embedding, toolchain, Wasmtime compiler/runtime and generated ABI machinery. Guest code can be untrusted within the demonstrated interface boundary. The native process itself has ordinary OS privileges.

The host assigns an identity to each store at construction. Bindings select the provider store and its actual guest export. They pass a sample and a result across stores. A protected write takes only a key and value. The broker consults the calling store's identity and explicit grants before insertion or overwrite. Every other caller receives permission-denied. The adapter's presence alone allows a request. Each linker starts empty and adds only recognized imports. No WASI context, environment, filesystem, socket or resource table is supplied.

A privileged dependency can act as a confused deputy. An extension can ask storage to change key 7 despite having no write grant. The interface does not accept a destination key. A substituted storage guest with the same grant could choose a different destination. Inspection exposes the potential route and its terminal grant without proving guest behavior or tracking information flow.

A single validation retains prepared artifacts through execution. Paths and symlinks remain mutable between invocations and different files can be read at different times. The graph supplies no artifact integrity or provenance guarantee. Each run begins with an empty map. Initialization may execute guest code, and a later trap provides no transactional rollback. Validation and inspection stop before initialization.

Execution supports synchronous acyclic calls over a bounded scalar interface registry. It rejects binding cycles before any store is instantiated. Resource handles, arbitrary interfaces, concurrency and reentrant calls are outside the supported boundary. The bounded scalar profile below limits guest and adapter resources. Native compiler and host allocations remain risks. The experiment supplies no production availability guarantee.

Tests check actual guest calls and broker outcomes, independent identities, overwritten on-disk bytes, an initialization trap, unknown imports, nested traps and denied overwrites. Runtime isolation still depends on the trusted implementation. [Execution tests](../tests/execution.rs) · [Broker](../src/broker.rs)

## Locked execution

The trusted computing base includes the host executable and its profile implementation, Wasmtime and adapters, the operating system and the trusted expected contract or its independently obtained digest. An operator may treat current manifest paths and bytes as candidates for comparison. Validation requires exact matches for the component set, bytes, bindings, grants, composition name, entrypoint and execution profile before instantiating any guest.

Changing both the composition and the expected contract can yield a self-consistent replacement. Trust the reviewed file's delivery channel or pin its digest separately. A hash cannot establish authorship, provenance or code safety. A malicious host can bypass verification and its own broker. The runtime executable has no cryptographic attestation. Locked execution verifies the input and policy. It gives no general guarantee of deterministic guest outputs.

Replacement after verification cannot redirect the retained prepared component. Unlocked execution still accepts any currently valid compatible implementation. Authorized guests may misuse existing grants and graph analysis cannot prove actual guest behavior. The current resource boundary leaves residual risks described below. [Evidence](experiments.md)

## v0.4 availability boundary

Assume hostile guest control flow, including core start functions, denied requests, traps, growth, repetition and delegation. Trust the local verifier, engine, kernel, toolchain and authorized selection of input locations. Format 2 pins effective limits and every store share. Unlocked execution accepts candidate authority within fixed host ceilings. Neither mode supplies WASI.

- One nonrenewable fuel share per store covers initialization and guest calls. The invocation engine receives one epoch interrupt. Fuel cannot bound native CPU or JIT work. Scheduler delays and blocking native functions can exceed a deadline.
- Store quotas charge initial and additional guest linear capacity and table slots. Core object counts, guest stack, static chain length, runtime depth and mediation attempts are bounded independently. The approved stack margins assume this platform and these adapters. Deserialization, engine internals, ABI machinery, guard regions and host overhead remain outside guest quotas.
- Every put and service attempt consumes host budget. Denials cannot grow details beyond their combined cap. Retained identifiers have bounded length. The protected map stores at most the approved number of scalar pairs. Termination preserves earlier effects. The demonstration text exposes map contents. Generic execution JSON excludes them.
- All commands use the same local readers. Manifest 64 KiB, lock 256 KiB, each binary 4 MiB, cumulative binary bytes 16 MiB per preparation including repeats. Graph and output complexity are limited by 32 IDs, 64-byte names, 32 bindings, one grant per ID and single-port topology. Offline diff processes two bounded records. Accepted documents and reports can expand relative to their encoded sizes.
- Opens use O_NONBLOCK and O_NOCTTY followed by regular-file checks on the descriptor. Metadata can reject early. The reader independently stops at limit plus one. Symlinks are followed. The operator must trust path access and ordinary local file semantics. This does not sandbox path traversal, stop every driver or remote filesystem from blocking, or exclude virtual files reporting regular-file mode. A mutable file can yield a mixed snapshot. Hashing covers precisely the compiled buffer.
- Wasmtime receives binary input only after these checks. Compiler validation and the minimal feature set reduce exposure. No compiler time or heap quota is established. Small inputs may still be costly. Virtual address exhaustion, native OOM, runtime bugs and OS failures remain possible. Use separate disposable processes or VMs with external time and memory controls for truly hostile artifacts.

For the v0.3.0 review, M1 is addressed within the [tested guest and mediation scope](adversarial-tests.md). Whole-process exhaustion remains open. L3 declaration preflight is implemented. M4 hidden type checking, M3 single-port scope and L4 repeated compilation remain tracked in the [review log](reviews/v0.3.0-independent-review.md).

## v0.4.1 profile boundary

The [v0.4.0 review](reviews/v0.4.0-independent-review.md) identified a separate host allocation path through internal component resources. The scalar profile disables component handle-table growth even in disconnected stores and initializers. It does not bound every nested component instance, compiled type or native metadata allocation. No resource-handle interface or new Wasmtime feature was added.

On the tested x86-64 Linux host the Wasmtime 51.0.1 defaults were a 4 GiB memory reservation, 2 GiB growth slack and a 32 MiB guard setting. SUNDER reduces the first two settings to 2 MiB each. It leaves guards, signal handling and bounds-check selection at engine defaults. The [Config source](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/config.rs) explains when the compiler needs explicit checks. A smaller reservation can require more checks. Movement may require a copy and two live mappings. A guard occupies address space even when it has no resident backing.

Logical bytes measure guest-accessible capacity. Virtual reservations include inaccessible ranges. RSS measures resident pages including native allocations. Compiler data, runtime tables, worker stacks, code and host allocator overhead have separate costs. Passing the 1 GiB experiment does not guarantee every admitted composition fits that ceiling. Keep OS limits for hostile preparation and execution.

Fuel and deadline checks at mediated imports precede protected effects and delegation. These checks cover observed exhaustion. Work between checks, including bulk operations or a native callback already in progress, can overrun a target. Select small memory caps for latency-sensitive workloads. Earlier writes survive subsequent failure.

## Invocation data in 0.5

Bounded profile v3 retains the protections above and allows changing the sample per invocation. A contract approves the full u16 range. A malicious extension could lie about calibration, request a write while initializing or influence a privileged recorder with a fabricated sample. A host checking the resulting map can establish consistency with the receipt, without establishing physical accuracy. Keep decisions about actuators or durable storage outside this example. [Worker deployment and CI](guides/deployment.md)
