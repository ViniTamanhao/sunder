# v0.1 feasibility assessment

| Question | Evidence and judgment |
| --- | --- |
| Can independent components communicate? | Yes. A Rust plugin imports record-sample and a separately compiled Rust storage guest exports it. Inputs 0, 42 and 65535 returned 100000, 100042 and 165535 through both stores. Replacing storage with a compatible trapping guest propagated the storage trap through the same bridge. |
| Can their direct authority differ? | Yes for the protected map. The host-assigned storage role can write any numeric key. The plugin role can invoke the broker but its request is denied. Neither guest receives OS imports. |
| Can unauthorized operations be rejected? | The denied guest probe left the whole map empty. The broker unit test also preserved an existing value across denied overwrites. Revocation denied the service write. Unbinding prevented plugin linking before its entry point ran. |
| Is indirect authority meaningful here? | Yes. Inspection identifies one possible route; running it changes key 7. Either policy edit removes the reported path. The interface accepts one sample and gives the caller no key parameter. Determining the actual destination requires knowing storage's behavior. |
| Is there a foundation for v0.2? | The single composition drives inspection, linking and grant checks. The two policy edits give a regression oracle for the first declarative representation. Broader graphs will need explicit interface and resource identities. |
| How much exists elsewhere? | Wasmtime, WIT and WASI already supply most underlying mechanisms. Spin documents typed composition and restricted dependency permissions. SUNDER's contribution here is the narrow policy experiment and its enforced, inspectable route. |
| Is a dedicated runtime justified? | A small reference embedding makes an inspection prediction experimentally falsifiable. This evidence alone does not justify a general deployment runtime. Evaluate the analyzer against an existing embedding before expanding the execution layer. |
| What remains risky? | A trusted bridge must preserve identity through every call. Local paths can change between inspection and execution. An authorized service can act as a confused deputy. Cross-store resource handles, reentrancy, performance, exhaustion and general reachability remain untested. |

The suite exercises six tests across broker, runtime and CLI. The normal demonstration and both denial scenarios use actual Wasmtime components. Spin conclusions are documentation-based. [Execution tests](../tests/execution.rs) · [Security model](security-model.md) · [Prior art](prior-art.md)

**CONDITIONAL GO — proceed toward v0.2 with analysis as the next experiment.** First express this same two-node composition in a minimal declarative model and require its inspection predictions to match all three observed execution outcomes. Compare the resulting explanation with Spin's representation before committing to a larger dedicated runtime.

## v0.2 assessment · 2026-12-11

| Question | Finding |
| --- | --- |
| Declarative compositions? | Four schema 1 manifests describe the approved, revoked, missing-binding and multi-hop cases. Renaming instances and switching between providers using the same binary worked in tests. |
| Artifact-aware validation? | Actual component types and Wasmtime pre-instantiation reject unresolved imports, wrong signatures, unknown host imports, malformed files and core modules. A component with a trapping initializer passed validation and failed during execution. |
| Multi-hop discovery? | Plugin and relay reached storage's explicit grant at distances two and one. Removing the grant removed both the basis for reachability and authorization for the downstream operation. |
| Explanations? | Text and JSON expose direct grants, ordered binding witnesses and the terminal holder. Graph tests include a diamond, multiple capabilities, cycles, ties and simultaneous direct and indirect reachability. |
| Shared policy? | The validated object supplies graph inputs, prepared instances, target selection and store-scoped grant lookup. Replacing a provider file after validation preserved the prepared guest's behavior. |
| Authority limitations? | Component-level reachability overapproximates what a particular interface and guest body permit. Only one real capability is modeled. No information-flow or resource-exhaustion guarantee follows. |
| Runtime generality? | The registry serves renamed instances, repeated artifacts, shared providers and nested guest calls. The single synchronous service port and scalar types bound applicability. |
| Inspection beyond alternatives? | The tested workflow answers the question in a single query and reproduces the effect of revocation. Spin inheritance, WAC composition JSON and Wacky mediation overlap. Comparative operator benefit remains unmeasured. |
| Suitable for contracts? | Prepared components provide an in-process validation/execution boundary. Separate invocations still select mutable files. A future contract must identify the bytes and specify the interpretation of grants, adapters and schema. |
| Risks before v0.3? | Define the scope of artifact and adapter identity, test a file replacement across invocations, and validate the value of a reviewed explanation against an existing deployment workflow. The pinned export type-check helper must be revisited on Wasmtime upgrades. |

Verification on Linux used the pinned Rust 1.100.1 toolchain and Wasmtime 51.0.1. All three guest builds, host and guest Clippy with warnings denied, workspace formatting, 13 tests (3 library, 3 CLI, 7 execution integration) and the native release build passed. A separate checkout built from an empty target directory with cached Cargo dependencies. The installed toolchain supplied the Wasm target.

**CONDITIONAL GO — proceed toward v0.3 with one contract experiment.** Start with the multi-hop fixture: review it, replace one provider while preserving its WIT shape, and specify how verification must reject the substitution before execution. Keep the current inspection format distinct from the future contract. A runnable comparative developer task would inform any decision to expand the runtime. [Runtime evidence](../tests/execution.rs) · [Comparative assessment](prior-art.md)

## v0.3 · Verifying reviewed compositions

| Question | Measured answer or remaining assumption |
| --- | --- |
| Stable artifact identity? | Known SHA-256 vectors pass. Two relocated projects with byte-identical guests produce identical complete lockfiles. Separate IDs can share one artifact digest. |
| Deterministic contracts? | The independent golden payload hashes to the expected ID. Binding reorder, component reorder, object key order, TOML comments and relocation preserve identity. |
| Coverage of current declarations? | The payload pins instance IDs and bytes, direct grants, both sides of each binding, entrypoint, composition identity, schema and profile. The profile fixes initialization order, store semantics, sample and broker behavior. |
| Compatible substitution before guest execution? | The substitute passes validation and fails old-contract verification. A valid trapping initializer in the first instance distinguishes a later digest failure from a runtime trap. |
| Validation-to-execution consistency? | After verification, replacing the selected path still executes the original provider. A new verification rejects the replacement. |
| Direct authority? | The candidate plugin grant appears separately and permits its actual direct operation. Revoking the provider grant produces a separately runnable composition with an empty map. |
| Indirect authority? | BFS explains expansions, reductions and changed reachable grant holders. Adding a downstream grant behind an existing holder keeps the shortest witness intact and reports the new holder. |
| Binding changes with unchanged reachability? | Rebinding to a different granted instance preserves the capability and reports the changed edge and witness. |
| Artifact change with unchanged graph? | The only change in the storage replacement report is the artifact. The approved candidate changes both receipt and written key. |
| Offline comparison? | After removing the provider artifact, inspection and diff still succeed, including deterministic JSON. |
| Trust assumptions? | Securely select the expected lock or independent ID. Trust the host, OS and Wasmtime. An internally consistent candidate with a new ID fails an independently pinned original ID. |
| Credible differentiation? | The combined review and execution workflow works for this bounded embedding. Spin already documents artifact pinning and prepared verification. Comparable graph review tooling and developer benefit remain open. |
| Suitable for hardening? | The verified boundary and real-guest regression suite provide a baseline for measuring exhaustion and containment under resource limits. |

The full verification workflow passed in the development checkout and an isolated tracked-source export with an initially empty build target. Both used Rust 1.100.1 and Wasmtime 51.0.1. Workspace formatting, host Clippy with warnings denied, all four release guest Clippy builds for wasm32-wasip2, guest compilation, 25 tests, the native release build and its substitution smoke test succeeded. All four independently rebuilt guest files compared byte-for-byte equal between these two builds. The regenerated multi-hop lock matched the documentation record. This observation applies only to these builds. The 13 original tests also passed before implementation.

**GO — Proceed toward v0.4.** Start with resource accounting for a complete locked invocation, including a guest initializer and synchronous calls across stores. Establish measurable per-run limits before broadening the adapter surface. The experiment supports further engineering within this threat model. Production readiness and end-user review effectiveness remain unestablished. [Transcripts and experiments](experiments.md) · [Prior art](prior-art.md)
