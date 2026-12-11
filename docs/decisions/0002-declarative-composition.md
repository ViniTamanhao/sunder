# ADR 2 · Validate a bounded interface registry and retain prepared components

Accepted for v0.2.0 on 2026-12-11.

**Context.** v0.1 attached one provider to a fixed plugin world. The new runtime needs independent instance identity and provider selection at multiple depths. Wasmtime instances and functions belong to their store. Dynamic calls can inspect and transport scalar values, but lifting a resource handle from one store gives no general ownership transfer into another.

**Decision.** Strict schema 1 TOML, ordered declarations and artifact-aware compilation produce one internally constructed Composition. Use Serde and the TOML parser for policy syntax and serde_json for inspection. These host-only dependencies add no guest imports. Preserve the pinned Wasmtime feature set. Use exact versioned storage and protected-kv adapters with generated typed imports and prechecked typed exports. Store a validated InstancePre and function indices. Each declared instance gets its own store. Fan-in shares the same live provider. Its lock guards the owning store for a synchronous call. Reject cycles with the binding path before initialization.

**Evidence.** The selected Wasmtime 51.0.1 crate exposes component_type, typed imports through LinkerInstance, instantiate_pre and get_export. Its binding generator checks top-level function types in preflight. Nested generated interface indices can perform only name lookup at this point. SUNDER uses Wasmtime's tuple type checker directly for record-sample and the entrypoint, including an explicit synchronous signature check. That helper is public but hidden from rustdoc and version-sensitive. TypedFunc::call handles canonical post-return in this release. Manual post_return is a deprecated no-op. Tests reject a type-mismatched provider and distinguish validation from a trapping initializer.

**Alternatives.** Dynamic Func calls would still require resource ownership, value conversion and reentrancy policy. WAC's composed binary and a single store would require a different attribution strategy. The bounded adapters cover the actual examples and keep arbitrary local identities out of the adapter code.

**Consequences.** The graph can analyze general labelled graphs while the current registry admits one service import per caller. It preserves separate direct grants and shortest potential indirect witnesses. Its results never configure the broker. Extending the registry requires static checks and typed runtime tests together. Mutable artifact selection across invocations remains a v0.3 concern.

[Wasmtime embedding](https://docs.wasmtime.dev/) · [Pinned Wasmtime source](https://github.com/bytecodealliance/wasmtime/tree/v51.0.1/crates/wasmtime/src/runtime/component) · [Component Model](https://component-model.bytecodealliance.org/) · [WAC](https://github.com/bytecodealliance/wac)
