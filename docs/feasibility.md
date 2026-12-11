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
