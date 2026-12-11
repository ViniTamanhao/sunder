# ADR 1 · One store per role and a typed host bridge

Accepted for v0.1 on 2026-12-11.

**Context.** The broker needs trusted caller attribution even when storage runs on behalf of the plugin. Wasmtime functions and instances belong to a store. [Wasmtime Store](https://docs.wasmtime.dev/api/wasmtime/struct.Store.html)

**Decision.** Put the identity and grant lookup in host-owned store context. Keep the storage export and store together in plugin host state. Forward the generated import to that export synchronously.

**Alternatives considered.** A composed component in one store could use separately wrapped host imports for attribution, requiring care to preserve role identity through composition. A native storage implementation would leave actual guest-to-guest interoperability untested.

**Rationale.** The fixed bridge preserves independent guest instantiation and attribution with two scalar arguments/results at the host boundary. A nested trap test can replace the storage implementation without changing the plugin.

**Consequences.** The host is trusted to bind the right store and export. Every cross-store call passes through native code. This experiment measures neither overhead nor suitability for resource handles, cycles or concurrent execution.
