# Prior art and technical investigation

Investigated on 2026-12-11. The SUNDER observations use Rust 1.100.1, Wasmtime 51.0.1, wit-bindgen 0.57.1 and wasm32-wasip2. Spin findings are a documentation comparison against v4 and manifest format 2. The local environment had no Spin CLI, so no comparative runtime measurement was made.

## What the implementation reuses

**Wasmtime.** Its component compiler validates and compiles the bytes. A linker resolves imports and checks compatibility; generated bindings call typed exports. Each store owns instance state and holds embedding-defined data. These primitives supply the execution boundary and a natural place for caller identity. Online API pages tracked a development version during investigation. Compatibility was checked against the downloaded 51.0.1 crate source and by compiling and exercising both worlds, including failed linking and nested traps. [Embedding guide](https://docs.wasmtime.dev/) · [Component API](https://docs.wasmtime.dev/api/wasmtime/component/) · [Linker](https://docs.wasmtime.dev/api/wasmtime/component/struct.Linker.html) · [Store](https://docs.wasmtime.dev/api/wasmtime/struct.Store.html) · [Wasmtime source](https://github.com/bytecodealliance/wasmtime)

**Component Model.** Interfaces describe typed operations. Worlds assemble required imports and provided exports. The canonical ABI and generated bindings carry the sample, receipt and results between languages and instances. The Rust target emits components directly. SUNDER supplies the binding choice and forwards the call between stores. WIT alone makes no promise about which host operations an implementation will perform. [Component Model guide](https://component-model.bytecodealliance.org/) · [Worlds](https://component-model.bytecodealliance.org/design/worlds.html) · [Rust guest workflow](https://component-model.bytecodealliance.org/language-support/building-a-simple-component/rust.html) · [Specification repository](https://github.com/WebAssembly/component-model)

**WASI.** WASI already defines capability-oriented interfaces for host services. An embedding decides which imports and resources to supply. SUNDER uses the Preview 2 compilation target and a custom application interface for the map. Removing all WASI definitions from consideration is practical for these small guests; a larger extension may require narrowly configured WASI services. [WASI](https://wasi.dev/) · [WASI security model](https://wasi.dev/security)

## Spin v4

Spin connects an imported WIT interface to a dependency that exports it. Applications can select local or packaged dependencies in the manifest. Spin's component configuration also restricts access to resources such as outbound destinations and key-value stores. These are substantive overlaps with both the execution prototype and the planned declarative composition work. [Spin applications and dependencies](https://spinframework.dev/v4/writing-apps) · [Manifest fields](https://spinframework.dev/v4/manifest-reference)

Dependencies start without access to manifest-controlled permissions. The parent can pass selected configuration categories using inherit_configuration, grant all categories, or apply a default to all dependencies. Selecting key_value_stores passes the parent's configured stores for that category. The documentation specifies failure when a dependency attempts a restricted operation without permission. [Dependency permissions](https://spinframework.dev/v4/writing-apps#dependency-permissions)

The SUNDER experiment assigns the write grant directly to storage while the caller lacks it. Spin's documented inheritance rule distributes parent configuration to dependencies; expressing this precise asymmetric grant using that rule alone would require the parent to have a permission to pass down. This observation concerns that configuration mechanism. Other Spin application layouts and custom interfaces need experimental comparison. [Spin dependency configuration](https://spinframework.dev/v4/writing-apps#dependency-permissions)

## Differentiation still to test

The candidate contribution is an explanation of potential authority paths tied to the same bindings and grants that an embedding enforces. A future contract could make a reviewed change reproducible. The feasibility demo validates one path only. It establishes neither a general static analysis nor a feature gap across the Spin ecosystem. A useful next comparison would present the same binding change to a developer using a Spin manifest and a SUNDER inspection, then check which authority changes each representation reveals.

## v0.2 comparison · 2026-12-11

We compared a local consumer binding to a local recording dependency, then considered removing that dependency's KV access. SUNDER's approved and revoked manifests were validated, inspected and run. The approved example gave the consumer a witness to the provider's grant. Revocation kept the typed call, removed the witness and denied the write. The multi-hop example also recorded the intermediate guest call.

For Spin, the closest common comparison is a local WIT dependency using a configured Spin key-value store. We traced the v4 manifest format 2 rules for a dependency with and without key_value_stores inheritance. A local `spin --version` attempt returned command not found. Running the SUNDER artifacts unchanged would additionally require an application trigger and an implementation of their custom protected-kv import. We compared documented declaration semantics without treating these application-specific differences as Spin failures. Spin runtime outcomes, third-party plugins and comparative usability remain unmeasured. [Spin applications](https://spinframework.dev/v4/writing-apps) · [Manifest reference](https://spinframework.dev/v4/manifest-reference) · [Spin repository](https://github.com/spinframework/spin)

| Review task | SUNDER 0.2 observed | Spin v4 documented |
| --- | --- | --- |
| Declare a provider | Bind exact consumer import to named local instance | Dependency table selects a local component by interface |
| Restrict its authority | Removing the provider grant prevented its write | Dependencies start restricted. Selected configuration categories can be inherited |
| Consumer without direct grant | Plugin lacked the grant held by storage | Consumer permissions can be omitted. Passing a store through inheritance requires the parent to have that store configured. An equivalent inverse grant was unverified |
| Explain indirect authority | Per-component shortest labelled path and terminal grant | Dependency reference and inheritance settings provide inputs to reason about the relationship. An equivalent built-in witness query was unverified |
| Review a changed declaration | Running explain on each manifest changed the answer | Removing inheritance changes which parent configuration reaches the dependency according to the documented rule |
| Machine-readable inspection | Deterministic schema-versioned JSON includes both direct and indirect authority | The manifest itself is machine-readable. The CLI reference documents JSON for some commands. An equivalent security-path JSON report was unverified |

Spin's dependency model and configuration inheritance already address concrete composition and permission problems. The comparison does not establish that independent grants require a dedicated runtime. [Dependency permissions](https://spinframework.dev/v4/writing-apps#dependency-permissions) · [CLI reference](https://spinframework.dev/v4/cli-reference)

WAC documents type-directed composition, world conformance tests and resolved composition JSON. It produces a composed component. Interpreting a host import as effective authority additionally requires knowledge of the embedding's mediation and grants. Machine-readable composition itself is established functionality. The WAC workspace reviewed listed 0.12.1. [WAC commands](https://github.com/bytecodealliance/wac) · [Workspace metadata](https://github.com/bytecodealliance/wac/blob/main/Cargo.toml)

The Wacky research prototype analyzes compositions and inserts policy-directed shims. Its work on per-component mediation and composition graphs is further overlap. We reviewed the authors' account and did not reproduce its experiments or determine whether it emits equivalent shortest capability witnesses. [Flexible access control for WebAssembly-based serverless computing](https://kth.diva-portal.org/smash/get/diva2%3A2046977/FULLTEXT01.pdf)

The requested versioned docs.rs pages were unavailable during the v0.2 check. We verified introspection, pre-instantiation, generated bindings and typed calls in the installed Wasmtime 51.0.1 crate and exercised them against compiled components. WIT defines compatibility boundaries. The embedding supplies the policy interpretation and store identity. [Embedding guide](https://docs.wasmtime.dev/) · [Component Model specification](https://github.com/WebAssembly/component-model) · [Adapter decision](decisions/0002-declarative-composition.md)

SUNDER now answers a specific authority question directly in text and JSON and can exercise the same approved composition. The evidence establishes that facility for one host capability. It does not establish a unique feature across competing tools, improved developer decision quality or lower review effort.
