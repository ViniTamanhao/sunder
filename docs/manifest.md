# Composition schema 1

A UTF-8 TOML document selects local files and declares instance-level policy. The schema number is independent of the executable and WIT package versions. Only schema 1 is accepted. Unknown fields at every level, repeated TOML declarations and conflicting bindings are errors.

| Field | Meaning |
| --- | --- |
| `schema-version` | Required integer, exactly 1 |
| `name` | Required composition identity |
| `components.ID.artifact` | Required nonempty local file path for this instance |
| `components.ID.capabilities` | Optional array of distinct known capability names, default empty |
| `bindings` | Optional array of tables, default empty. Each has string fields `consumer`, `import`, `provider`, `export` |
| `entrypoint` | Optional single table with string fields `component` and `export`. Execution requires it |

At least one component is required. Composition and instance names match `[a-z][a-z0-9-]*`. Each instance has its own store and direct grants even when artifact paths coincide. The only grant is `protected-kv`, permission to insert or replace any numeric key in the per-run host map. A declaration records configured authority even if the selected guest never requests it.

Paths resolve against the directory of the supplied manifest path. Absolute paths are accepted. Linux follows symlinks, including intermediate directories, and permits parent traversal. A symlink to a manifest uses the supplied link's directory as its base. The host reads files with the operator's filesystem authority. URL-style paths are rejected. Dollar signs and tildes are literal characters. Schema 1 supplies no registry resolution, shell expansion, inheritance or executable configuration.

Binding endpoints must exist. Each consumer import gets exactly one provider. Both interface names must equal `sunder:demo/storage@0.1.0`; both sides must implement the registered signature. The mediated host import `sunder:demo/protected-kv@0.1.0` may be present without a grant. All other imports and unregistered exported interfaces fail validation. Additional standalone exports are private to the component unless selected by a supported adapter. The only entrypoint is a synchronous top-level `run(sample: u16) -> result<u32>`.

The validator checks structure and cycles, reads and compiles each artifact, checks the selected export signatures and prepares its linker. Validation can succeed without an entrypoint. Instantiation and guest calls can subsequently trap. A prepared composition retains the compiled artifacts for that invocation. Each manifest-based invocation loads current artifact bytes.

[Complete approved example](../examples/storage-demo/sunder.toml) · [Revoked grant](../examples/revoked-grant/sunder.toml) · [Intentionally unresolved import](../examples/missing-binding/sunder.toml) · [Multi-hop example](../examples/multi-hop/sunder.toml)

## Contract projection

Schema-version, composition name, instance IDs, exact resolved artifact bytes, capabilities, all four fields of every binding and the optional entrypoint affect identity. The host adds the versioned adapter and engine constraints. Artifact paths are resolution locators. Absolute and relative paths, symlinks, comments and declaration reordering produce the same contract when the resolved declarations and bytes agree. Omitting capabilities or bindings is equivalent to the empty declaration. An absent entrypoint becomes explicit null. An inspection-only composition can be recorded and verified, while run still requires an entrypoint. The adapter defines deterministic initialization across all components. [Contract format](execution-contracts.md)

## Finite execution

Optional [resources and component overrides](resource-policy.md) are strict schema 1 extensions in v0.4. Their effective values enter format 2 contracts. Names are limited to 64 ASCII bytes. The host admits up to 32 components and 32 bindings, one grant and one service port per ID, and at most six service edges on any execution path.

## Interface and input reference

The [WIT package](../wit/demo.wit) fixes version 0.1.0 for both interfaces. The linker supplies no WASI, environment, clocks or filesystem. It admits a single synchronous service import per consumer. Several consumers may share a provider. A relay can export the same interface it imports. Extra standalone functions have no host entry path.

| Boundary | Value and effect |
|---|---|
| Entrypoint | `run(sample: u16) -> result<u32>` receives the invocation sample. An error case carries no payload. |
| `sunder:demo/storage@0.1.0` | `record-sample(sample: u16) -> result<u32>` executes in the bound provider's store. The interface alone promises no write. |
| `sunder:demo/protected-kv@0.1.0` | `put(key: u32, value: u32) -> result<_, error-code>` checks the calling store's grant before changing the map. Missing authority returns `permission-denied`. Exhausted budgets terminate the invocation. |

All application values have fixed width. The adapter lifts no guest strings or lists. Wasmtime still needs native resources to compile components and perform ABI checks. Profile v3 allows the host to select any u16. In the [sensor composition](../examples/moisture/sunder.toml) the entry sample is an ADC reading and the service sample is an integer percentage. These units belong to the application. The operator must review both implementations and the contract.
