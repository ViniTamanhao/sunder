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

## v0.4 · Can the approved composition resist resource abuse?

| Question | Evidence and qualification |
|---|---|
| 1. Invocation computation | The sum of starting store fuel is bounded by the selected total. Wasmtime's accounting points limit guest computation. No CPU-time equivalence is assumed. |
| 2. Initialization | A looping core start failed during initialization. A real locked start called its provider under the same metering. |
| 3. Delegation | Repeated calls exhausted one provider balance. A looping downstream storage component failed at depth two. No transfer or refuel path exists. |
| 4. Memory and tables | Initial, growth, engine maximum and object-count tests rejected excess. |
| 5. Aggregate meaning | Each store charges all exposed growth against its partition. Two memories and two stores demonstrated the bound. Capacity may be stranded. |
| 6. Denied flood | 32 denials retained three details. Attempt 33 terminated. Zero keys changed. |
| 7. Protected state | Key count is finite. At capacity only overwrites succeed. Earlier effects survive. |
| 8. Native delegation | Seven edges fail structurally. A lower runtime cap stopped the second edge. Worker and Wasm stack budgets remain platform assumptions. |
| 9. Inputs | Descriptor checks, actual byte limits, aggregate repeated-byte charges and topology ceilings rejected the tested cases. Native compilation is still exposed. |
| 10. Policy pinning | Equal defaults produced identical contracts. Unapproved increases, reductions and store changes failed before guest execution. |
| 11. Review | Deterministic format 2 diff reports separate numeric directions, mixed grant changes and unrecorded historical values. |
| 12. Cost | Median CLI locked execution was 16.51 ms versus 13.98 ms on the same host. Prepared multi-hop was 1.13 ms. [Method and dispersion](benchmarks.md) |
| 13. Remaining risks | Compiler cost, host memory and scheduling, drivers, engine vulnerabilities, nontransactional effects, confused deputies and contract trust. |
| 14. Practical next step | A controlled extension pilot can test whether reviewers understand authority and resource changes. No production isolation claim follows. |

**CONDITIONAL GO** for a v0.5 pilot. Start with one real extension and an updated dependency, measure legitimate budgets, and ask reviewers to identify a changed grant and budget before approving the candidate. Keep independent OS containment for untrusted compilation. [Security boundary](security-model.md) · [Experiments](adversarial-tests.md)

## v0.4.1 · Independent corrective reassessment

The same reviewed multi-hop guests now complete under an external 1 GiB virtual address ceiling. Profile v2 prevents internal handle-table allocation and checks the caller before native effects. A valid earlier write remains visible on later fuel failure. A 48 MiB bulk operation illustrates delayed interruption. Logical quotas and epoch polling do not guarantee process availability or real-time behavior.

The new mapping policy reduced the observed virtual-size increase per small test memory from 4160 MiB to 66 MiB. A grow crossing the reservation cost about 1.42 ms including teardown, compared with 0.011 ms in the original configuration. Similar locked CLI medians on the small example cannot establish general performance parity. [Measurements](benchmarks.md) · [Review closure](reviews/v0.4.0-independent-review.md)

**CONDITIONAL GO** for a controlled v0.5 extension pilot. First measure legitimate memory growth and latency under external OS containment, and require explicit review of the migrated profile. Retain separate process protection for untrusted compilation and account for native overhead.

## 0.5.0 · Can a developer evaluate an extension independently?

**CONDITIONAL GO.** Continue with a small external evaluation after resolving the release blockers. Keep the runtime focused on testing decisions made during review. The strongest evidence is that a realistic provider replacement left a sensor's output and direct grants unchanged but changed its ability to influence host state. Review surfaced that distinction, and selecting the former approval prevented the effect.

### Architecture and enforcement

| Question | Assessment |
|---|---|
| Did the architecture work? | Yes within the registered WIT boundary. One validated composition drives analysis, prelinking, allocation, authorization and contract projection. |
| Are permissions enforced? | The store identifies the writer. Revocation leaves the map empty. No reachability result grants a write. The actual grant permits arbitrary numeric keys. |
| Can reviewers explain indirect authority? | The witness links sensor to sink and its grant. Offline comparison retains every reachable holder. A path cannot prove the guest will exercise it. |
| Can a reviewed composition be verified? | Locked execution checks the complete profile, declarations and compiled bytes before initialization and consumes the retained preparation. A trusted approval channel remains essential. |
| Are meaningful changes visible? | The update changes binary, direct grant, reachable holder and host operation allowance. A standalone sensor rebuild separately produced an artifact-only change. |
| Are budgets enforceable? | The one-call preview and two-operation recorder completed. With one allowed host attempt the updated guest terminated before writing. The inherited adversarial suite covers exhaustion, initialization, denial, ABI failures and deadline cleanup. Native compilation and process memory require external controls. |

### Developer value

| Question | Assessment |
|---|---|
| Can an independent guest do useful work? | A standalone sensor converted ADC readings to percentages. The modified calibration returned 75 for 1500. No internal runtime edits were needed. |
| Does the example justify separate principals? | Yes for reviewing a recorder allowed to affect controller state. The map is transient and a compromised sensor can fabricate readings. A pure calculation without an authority boundary would gain less. |
| Is the workflow understandable? | Local scripted checks cover onboarding and rejection. Human comprehension remains unmeasured. Developers still need to distinguish service errors from runtime termination and a lock from a trusted approval. |
| Are the docs sufficient? | The [index](README.md) links runnable tutorials, review, embedding, deployment and reference material. Commands and relative file links were checked. An independent reader has yet to evaluate them. |
| Can SUNDER be evaluated independently? | The extracted Linux bundle ran with a minimal PATH and no Rust build step. The separate starter required the pinned Rust toolchain. Cross-distribution compatibility remains unverified. |
| Is it differentiated? | The [comparison](evaluation.md) found a useful integrated review decision for this interface. Existing tools cover important individual steps. The experiments establish neither broad superiority nor demand for a second general-purpose runtime. |

### Decision and next evidence

The [measurements](benchmarks.md) put verification including preparation at about 10.56 ms median and prepared execution at 0.78 ms for the recorder. These costs can fit occasional one-shot evaluations. They give little evidence about sustained sensor ingestion. The [Linux worker](guides/deployment.md) also verified and executed the recorder under a 1 GiB address-space ceiling. Compilation overhead, scheduler variation, the hidden Wasmtime signature helper, a single service port and the limited usefulness of a transient map remain risks.

Public distribution requires a maintainer license decision, dependency notice review and a confirmed private security reporting route. Run hosted CI on the selected revision and validate packaging on another Linux installation before announcing availability. No hosted run or external adoption is claimed.

The next investment should be a bounded evaluation. Give unfamiliar developers the preview, recorder and an artifact-only replacement. Record whether they can identify the writer, describe its actual scope, notice the budget change, reject the stale lock and adopt exactly the intended candidate. Compare their decisions with their usual embedding workflow. If reviewers want the analysis but prefer existing hosts, prioritize integration research before extending the runtime.
